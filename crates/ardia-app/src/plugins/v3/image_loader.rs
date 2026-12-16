use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ardia_shell::materialize::{ImageKind, ImageLoader, ImageTracker, MAX_LOCAL_IMAGE_BYTES};
use futures::AsyncReadExt as _;
use gpui::{
    AnyWindowHandle, App, Asset, BorrowAppContext, EntityId, FocusHandle, Global, Image,
    ImageCacheError, ImageFormat, ImageSource, RenderImage, SharedUri, SvgRenderer, Window,
};
use http_client::AsyncBody;
use parking_lot::Mutex;

use super::host::{PluginCtx, fs_guard};
use crate::shell::{ImageFetchLimiter, MAX_GPUI_IMAGE_BYTES, check_decoded_image_dimensions};

pub const MAX_PLUGIN_IMAGE_DECODED_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_PLUGIN_IMAGE_SVG_BYTES: usize = 1024 * 1024;
pub const MAX_CONCURRENT_FILE_IMAGE_LOADS: usize = 16;
pub const MAX_CACHED_IMAGES_PER_OWNER: usize = 256;
pub const MIN_IMAGE_EVICT_AGE: Duration = Duration::from_secs(2);

#[derive(Default)]
struct BudgetState {
    used: u64,
    by_token: HashMap<u64, u64>,
    by_key: HashMap<PluginImageKey, u64>,
}

pub(crate) struct PluginImageBudget {
    limit: u64,
    state: Mutex<BudgetState>,
}

pub(crate) struct BudgetLease {
    budget: Arc<PluginImageBudget>,
    token: u64,
    reserved: u64,
    committed: bool,
}

impl Drop for BudgetLease {
    fn drop(&mut self) {
        if !self.committed && self.reserved > 0 {
            self.budget.release_for_token(self.token, self.reserved);
        }
    }
}

impl BudgetLease {
    fn adjust(&mut self, actual: u64) -> anyhow::Result<()> {
        if actual > self.reserved {
            let extra = actual - self.reserved;
            self.budget.reserve_raw(self.token, extra)?;
            self.reserved = actual;
        } else if actual < self.reserved {
            self.budget
                .release_for_token(self.token, self.reserved - actual);
            self.reserved = actual;
        }
        Ok(())
    }

    fn commit(mut self, key: Option<PluginImageKey>) {
        if let Some(key) = key
            && self.reserved > 0
        {
            self.budget.record_key(key, self.reserved);
        }
        self.committed = true;
    }
}

impl PluginImageBudget {
    pub(crate) fn new(limit: u64) -> Arc<Self> {
        Arc::new(Self {
            limit,
            state: Mutex::new(BudgetState::default()),
        })
    }

    fn reserve_raw(&self, token: u64, bytes: u64) -> anyhow::Result<()> {
        if bytes == 0 {
            return Ok(());
        }
        let mut state = self.state.lock();
        let next = state
            .used
            .checked_add(bytes)
            .filter(|total| *total <= self.limit)
            .ok_or_else(|| anyhow::anyhow!("plugin image memory budget exceeded"))?;
        state.used = next;
        *state.by_token.entry(token).or_insert(0) += bytes;
        Ok(())
    }

    fn release_for_token(&self, token: u64, bytes: u64) {
        if bytes == 0 {
            return;
        }
        let mut state = self.state.lock();
        let drop_amount = if let Some(entry) = state.by_token.get_mut(&token) {
            let drop_amount = (*entry).min(bytes);
            *entry -= drop_amount;
            let empty = *entry == 0;
            if empty {
                state.by_token.remove(&token);
            }
            drop_amount
        } else {
            0
        };
        state.used = state.used.saturating_sub(drop_amount);
    }

    fn record_key(&self, key: PluginImageKey, bytes: u64) {
        let mut state = self.state.lock();
        *state.by_key.entry(key).or_insert(0) += bytes;
    }

    pub(crate) fn release_key(&self, key: &PluginImageKey) {
        let mut state = self.state.lock();
        let Some(amount) = state.by_key.remove(key) else {
            return;
        };
        let token = key.runtime_token();
        let drop_amount = if let Some(entry) = state.by_token.get_mut(&token) {
            let drop_amount = (*entry).min(amount);
            *entry -= drop_amount;
            let empty = *entry == 0;
            if empty {
                state.by_token.remove(&token);
            }
            drop_amount
        } else {
            0
        };
        state.used = state.used.saturating_sub(drop_amount);
    }

    pub(crate) fn release_token(&self, token: u64) {
        let mut state = self.state.lock();
        state.by_key.retain(|key, _| key.runtime_token() != token);
        if let Some(amount) = state.by_token.remove(&token) {
            state.used = state.used.saturating_sub(amount);
        }
    }

    pub(crate) fn try_reserve(
        self: &Arc<Self>,
        token: u64,
        bytes: u64,
    ) -> anyhow::Result<BudgetLease> {
        self.reserve_raw(token, bytes)?;
        Ok(BudgetLease {
            budget: Arc::clone(self),
            token,
            reserved: bytes,
            committed: false,
        })
    }

    #[cfg(test)]
    fn used(&self) -> u64 {
        self.state.lock().used
    }
}

struct PluginImageContext {
    storage_dir: PathBuf,
    plugin_dir: PathBuf,
    config_dir: PathBuf,
    allow_ardia_data: bool,
    allow_arbitrary_fs: bool,
    budget: Arc<PluginImageBudget>,
    file_limiter: Arc<ImageFetchLimiter>,
}

#[derive(Clone)]
enum PluginImageRequest {
    File(PathBuf),
    Uri(SharedUri),
    Inline(Arc<Image>),
    InlineKey(u64),
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum PluginImageKey {
    File(u64, PathBuf),
    Uri(u64, SharedUri),
    Inline(u64, u64),
}

impl PluginImageKey {
    fn runtime_token(&self) -> u64 {
        match self {
            PluginImageKey::File(token, _)
            | PluginImageKey::Uri(token, _)
            | PluginImageKey::Inline(token, _) => *token,
        }
    }
}

#[derive(Clone)]
struct PluginImageSource {
    runtime_token: u64,
    request: PluginImageRequest,
    context: Arc<PluginImageContext>,
}

impl PluginImageSource {
    fn key(&self) -> PluginImageKey {
        match &self.request {
            PluginImageRequest::File(path) => {
                PluginImageKey::File(self.runtime_token, path.clone())
            }
            PluginImageRequest::Uri(uri) => PluginImageKey::Uri(self.runtime_token, uri.clone()),
            PluginImageRequest::Inline(image) => {
                PluginImageKey::Inline(self.runtime_token, image.id())
            }
            PluginImageRequest::InlineKey(id) => PluginImageKey::Inline(self.runtime_token, *id),
        }
    }

    fn removal_handle(&self) -> Self {
        let request = match &self.request {
            PluginImageRequest::Inline(image) => PluginImageRequest::InlineKey(image.id()),
            other => other.clone(),
        };
        Self {
            runtime_token: self.runtime_token,
            request,
            context: Arc::clone(&self.context),
        }
    }
}

impl PartialEq for PluginImageSource {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for PluginImageSource {}

impl Hash for PluginImageSource {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

struct CachedEntry {
    seq: u64,
    last_used: Instant,
    handle: PluginImageSource,
}

enum RecordOutcome {
    Accepted(Vec<PluginImageSource>),
    Full,
}

#[derive(Default)]
struct OwnerImageCache {
    next_seq: u64,
    order: BTreeMap<u64, PluginImageKey>,
    entries: HashMap<PluginImageKey, CachedEntry>,
    views: HashMap<EntityId, HashSet<PluginImageKey>>,
    view_handles: HashMap<EntityId, (AnyWindowHandle, FocusHandle)>,
    active: HashMap<PluginImageKey, usize>,
    fully_pinned: bool,
    refused: bool,
    pending_retry: Option<u64>,
}

impl OwnerImageCache {
    fn set_view_images(&mut self, view: EntityId, keys: HashSet<PluginImageKey>) {
        if self.views.get(&view) == Some(&keys) {
            return;
        }
        let previous = self.views.remove(&view).unwrap_or_default();
        if keys.is_empty() {
            self.view_handles.remove(&view);
            if previous.is_empty() {
                return;
            }
        }
        self.fully_pinned = false;
        for key in previous.difference(&keys) {
            if let Some(count) = self.active.get_mut(key) {
                *count -= 1;
                if *count == 0 {
                    self.active.remove(key);
                }
            }
        }
        for key in keys.difference(&previous) {
            *self.active.entry(key.clone()).or_default() += 1;
        }
        if !keys.is_empty() {
            self.views.insert(view, keys);
        }
    }

    fn unpin_hidden_views(&mut self, cx: &mut App) {
        let hidden = self
            .view_handles
            .iter()
            .filter_map(|(&view, (window, focus))| {
                let rendered = window
                    .update(cx, |_, window, _| focus.is_rendered(window))
                    .unwrap_or(false);
                (!rendered).then_some(view)
            })
            .collect::<Vec<_>>();
        for view in hidden {
            self.set_view_images(view, HashSet::new());
        }
    }

    fn oldest_inactive(&mut self) -> Option<&CachedEntry> {
        if self.fully_pinned {
            return None;
        }
        let oldest = self
            .order
            .values()
            .find(|key| !self.active.contains_key(*key))
            .and_then(|key| self.entries.get(key));
        if oldest.is_none() && self.view_handles.is_empty() {
            self.fully_pinned = true;
        }
        oldest
    }

    fn record(
        &mut self,
        source: &PluginImageSource,
        cap: usize,
        now: Instant,
        min_age: Duration,
    ) -> RecordOutcome {
        let key = source.key();
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        if let Some(entry) = self.entries.get_mut(&key) {
            self.order.remove(&entry.seq);
            entry.seq = seq;
            entry.last_used = now;
            self.order.insert(seq, key);
            return RecordOutcome::Accepted(Vec::new());
        }
        let mut evicted = Vec::new();
        while self.entries.len() >= cap {
            let Some(oldest) = self
                .oldest_inactive()
                .filter(|entry| now.saturating_duration_since(entry.last_used) >= min_age)
            else {
                self.refused = true;
                return RecordOutcome::Full;
            };
            let seq = oldest.seq;
            if let Some(key) = self.order.remove(&seq)
                && let Some(removed) = self.entries.remove(&key)
            {
                evicted.push(removed.handle);
            }
        }
        self.order.insert(seq, key.clone());
        self.entries.insert(
            key,
            CachedEntry {
                seq,
                last_used: now,
                handle: source.removal_handle(),
            },
        );
        RecordOutcome::Accepted(evicted)
    }

    fn retry_wait(&mut self, now: Instant, min_age: Duration, token: u64) -> Option<Duration> {
        if !self.refused || self.pending_retry.is_some() {
            return None;
        }
        let wait = if let Some(oldest) = self.oldest_inactive() {
            min_age.saturating_sub(now.saturating_duration_since(oldest.last_used))
        } else if self.fully_pinned {
            return None;
        } else {
            self.fully_pinned = true;
            Duration::ZERO
        };
        self.pending_retry = Some(token);
        Some(wait)
    }

    fn retry_due(&mut self, token: u64) -> bool {
        if self.pending_retry != Some(token) {
            return false;
        }
        self.pending_retry = None;
        self.refused = false;
        true
    }

    fn drain_sources(self) -> Vec<PluginImageSource> {
        self.entries
            .into_values()
            .map(|entry| entry.handle)
            .collect()
    }
}

#[derive(Default)]
struct CachedPluginImages {
    by_owner: HashMap<String, OwnerImageCache>,
    next_retry: u64,
}

impl Global for CachedPluginImages {}

impl CachedPluginImages {
    fn register(&mut self, owner: &str, source: &PluginImageSource, now: Instant) -> RecordOutcome {
        self.by_owner.entry(owner.to_owned()).or_default().record(
            source,
            MAX_CACHED_IMAGES_PER_OWNER,
            now,
            MIN_IMAGE_EVICT_AGE,
        )
    }
}

fn schedule_image_retry(owner: &str, cx: &mut App) {
    let now = cx.background_executor().now();
    let images = cx.default_global::<CachedPluginImages>();
    let token = images.next_retry;
    let Some(cache) = images.by_owner.get_mut(owner) else {
        return;
    };
    let Some(wait) = cache.retry_wait(now, MIN_IMAGE_EVICT_AGE, token) else {
        return;
    };
    let sweep = cache.fully_pinned;
    images.next_retry += 1;
    let owner = owner.to_owned();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(wait).await;
        cx.update(|cx| {
            let retry = cx.update_global::<CachedPluginImages, _>(|images, cx| {
                let Some(cache) = images.by_owner.get_mut(&owner) else {
                    return false;
                };
                if !cache.retry_due(token) {
                    return false;
                }
                if !sweep {
                    cx.refresh_windows();
                    return false;
                }
                cache.refused = true;
                cache.unpin_hidden_views(cx);
                !cache.fully_pinned
            });
            if retry {
                schedule_image_retry(&owner, cx);
            }
        });
    })
    .detach();
}

pub(super) fn release_owner_assets(owner: &str, cx: &mut App) {
    if !cx.has_global::<CachedPluginImages>() {
        return;
    }
    let Some(cache) = cx.global_mut::<CachedPluginImages>().by_owner.remove(owner) else {
        return;
    };
    let mut released_tokens: HashSet<(usize, u64)> = HashSet::new();
    for source in cache.drain_sources() {
        cx.remove_asset::<PluginImageAsset>(&source);
        let ptr = Arc::as_ptr(&source.context.budget) as usize;
        if released_tokens.insert((ptr, source.runtime_token)) {
            source.context.budget.release_token(source.runtime_token);
        }
    }
}

#[derive(Clone)]
enum PluginImageAsset {}

impl Asset for PluginImageAsset {
    type Source = PluginImageSource;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(
        source: Self::Source,
        cx: &mut App,
    ) -> impl std::future::Future<Output = Self::Output> + Send + 'static {
        let client = cx.http_client();
        let svg_renderer = cx.svg_renderer();
        let token = source.runtime_token;
        let key = source.key();
        async move {
            let bytes = match source.request {
                PluginImageRequest::File(path) => {
                    let _slot = source.context.file_limiter.acquire().await;
                    let roots = fs_guard::ProtectedRoots {
                        storage_dir: &source.context.storage_dir,
                        plugin_dir: &source.context.plugin_dir,
                        config_dir: &source.context.config_dir,
                        allow_ardia_data: source.context.allow_ardia_data,
                        allow_arbitrary_fs: source.context.allow_arbitrary_fs,
                    };
                    load_bounded_file_bytes(&path, &roots, MAX_LOCAL_IMAGE_BYTES)
                        .map_err(|error| ImageCacheError::Other(Arc::new(error)))?
                }
                PluginImageRequest::Uri(uri) => {
                    let mut response = client
                        .get(uri.as_ref(), AsyncBody::empty(), true)
                        .await
                        .map_err(|error| ImageCacheError::Other(Arc::new(error)))?;
                    let mut body = Vec::new();
                    response
                        .body_mut()
                        .take(MAX_GPUI_IMAGE_BYTES.saturating_add(1) as u64)
                        .read_to_end(&mut body)
                        .await
                        .map_err(|error| ImageCacheError::Io(Arc::new(error)))?;
                    if body.len() > MAX_GPUI_IMAGE_BYTES {
                        return Err(ImageCacheError::Other(Arc::new(anyhow::anyhow!(
                            "image response exceeds byte limit"
                        ))));
                    }
                    if !response.status().is_success() {
                        let text = String::from_utf8_lossy(&body);
                        let first_line = text.lines().next().unwrap_or("").trim_end().to_owned();
                        return Err(ImageCacheError::BadStatus {
                            uri,
                            status: response.status(),
                            body: first_line,
                        });
                    }
                    body
                }
                PluginImageRequest::Inline(image) => image.bytes().to_vec(),
                PluginImageRequest::InlineKey(_) => {
                    return Err(ImageCacheError::Other(Arc::new(anyhow::anyhow!(
                        "inline image data unavailable"
                    ))));
                }
            };
            decode_bounded_image(
                bytes,
                svg_renderer,
                &source.context.budget,
                token,
                Some(key),
            )
            .map_err(|error| ImageCacheError::Other(Arc::new(error)))
        }
    }
}

fn map_image_format(format: image::ImageFormat) -> anyhow::Result<ImageFormat> {
    match format {
        image::ImageFormat::Png => Ok(ImageFormat::Png),
        image::ImageFormat::Jpeg => Ok(ImageFormat::Jpeg),
        image::ImageFormat::Gif => Ok(ImageFormat::Gif),
        image::ImageFormat::WebP => Ok(ImageFormat::Webp),
        image::ImageFormat::Bmp => Ok(ImageFormat::Bmp),
        image::ImageFormat::Ico => Ok(ImageFormat::Ico),
        image::ImageFormat::Tiff => Ok(ImageFormat::Tiff),
        image::ImageFormat::Pnm => Ok(ImageFormat::Pnm),
        other => anyhow::bail!("unsupported image format {other:?}"),
    }
}

fn render_image_bytes(render: &RenderImage) -> u64 {
    (0..render.frame_count())
        .filter_map(|index| render.as_bytes(index))
        .map(|frame| frame.len() as u64)
        .sum()
}

pub(crate) fn load_bounded_file_bytes(
    path: &Path,
    roots: &fs_guard::ProtectedRoots<'_>,
    max_bytes: usize,
) -> anyhow::Result<Vec<u8>> {
    let real = fs_guard::path_refusal(path, roots).map_err(|why| anyhow::anyhow!("{why}"))?;
    let file = fs_guard::open_read(&real, roots).map_err(|why| anyhow::anyhow!("{why}"))?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        anyhow::bail!("image path is not a regular file");
    }
    if meta.len() > max_bytes as u64 {
        anyhow::bail!("image file exceeds byte limit");
    }
    let mut bytes = Vec::new();
    file.take((max_bytes as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        anyhow::bail!("image file exceeds byte limit");
    }
    Ok(bytes)
}

fn decode_bounded_image(
    bytes: Vec<u8>,
    svg_renderer: SvgRenderer,
    budget: &Arc<PluginImageBudget>,
    token: u64,
    key: Option<PluginImageKey>,
) -> anyhow::Result<Arc<RenderImage>> {
    if let Ok(format) = image::guess_format(&bytes) {
        let estimated = check_decoded_image_dimensions(&bytes)?;
        let mut lease = budget.try_reserve(token, estimated)?;
        let gpui_format = map_image_format(format)?;
        let render = Image::from_bytes(gpui_format, bytes).to_image_data(svg_renderer)?;
        let actual = render_image_bytes(&render);
        lease.adjust(actual)?;
        lease.commit(key);
        return Ok(render);
    }
    if bytes.len() > MAX_PLUGIN_IMAGE_SVG_BYTES {
        anyhow::bail!("svg image exceeds byte limit");
    }
    let mut lease = budget.try_reserve(token, bytes.len() as u64)?;
    let render = Image::from_bytes(ImageFormat::Svg, bytes).to_image_data(svg_renderer)?;
    let actual = render_image_bytes(&render);
    lease.adjust(actual)?;
    lease.commit(key);
    Ok(render)
}

fn net_host_matches(host: &str, declared: &str) -> bool {
    let trimmed = declared.trim();
    if trimmed == "*" {
        return true;
    }
    let pattern = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let authority = pattern.split('/').next().unwrap_or("");
    let host_part = if authority.starts_with('[') {
        authority
            .split_once(']')
            .map_or(authority, |(bracketed, _)| {
                bracketed.trim_start_matches('[')
            })
    } else {
        authority.split(':').next().unwrap_or("")
    };
    if host_part.is_empty() {
        return false;
    }
    if let Some(suffix) = host_part.strip_prefix("*.") {
        let lower_host = host.to_ascii_lowercase();
        let lower_suffix = suffix.to_ascii_lowercase();
        lower_host == lower_suffix
            || (lower_host.ends_with(&lower_suffix)
                && lower_host
                    .as_bytes()
                    .get(lower_host.len().saturating_sub(lower_suffix.len() + 1))
                    == Some(&b'.'))
    } else {
        host.eq_ignore_ascii_case(host_part)
    }
}

fn custom_source(owner: String, source: PluginImageSource) -> ImageSource {
    ImageSource::Custom(Arc::new(move |window: &mut Window, cx: &mut App| {
        let now = cx.background_executor().now();
        let images = cx.default_global::<CachedPluginImages>();
        match images.register(&owner, &source, now) {
            RecordOutcome::Accepted(evicted) => {
                for old in evicted {
                    cx.remove_asset::<PluginImageAsset>(&old);
                    old.context.budget.release_key(&old.key());
                }
                window.use_asset::<PluginImageAsset>(&source, cx)
            }
            RecordOutcome::Full => {
                schedule_image_retry(&owner, cx);
                Some(Err(ImageCacheError::Other(Arc::new(anyhow::anyhow!(
                    "plugin image cache limit reached"
                )))))
            }
        }
    }))
}

pub(super) fn plugin_image_tracker(ctx: &PluginCtx) -> ImageTracker {
    let token = ctx.runtime_token;
    let owner = ctx.owner();
    Arc::new(move |view, shown, cx| {
        let (handles, kinds) = shown
            .map(|shown| ((shown.window, shown.focus), shown.kinds))
            .unzip();
        let keys = kinds
            .unwrap_or_default()
            .into_iter()
            .filter_map(|kind| match kind {
                ImageKind::Inline(image) => Some(PluginImageKey::Inline(token, image.id())),
                ImageKind::Uri(uri) => Some(PluginImageKey::Uri(token, uri)),
                ImageKind::File(path) => Some(PluginImageKey::File(token, path)),
                ImageKind::Asset(_) => None,
            })
            .collect::<HashSet<_>>();
        let images = cx.default_global::<CachedPluginImages>();
        let cache = if keys.is_empty() {
            let Some(cache) = images.by_owner.get_mut(&owner) else {
                return;
            };
            cache
        } else {
            let cache = images.by_owner.entry(owner.clone()).or_default();
            if let Some(handles) = handles {
                cache.view_handles.insert(view, handles);
            }
            cache
        };
        cache.set_view_images(view, keys);
        schedule_image_retry(&owner, cx);
    })
}

pub(super) fn plugin_image_loader(
    ctx: &PluginCtx,
    budget: Arc<PluginImageBudget>,
    file_limiter: Arc<ImageFetchLimiter>,
) -> ImageLoader {
    let net_hosts = ctx.manifest.capabilities.net.clone();
    let allow_arbitrary_fs = ctx.manifest.capabilities.fs.is_some();
    let allow_fs = allow_arbitrary_fs || ctx.effective.ardia_data;
    let runtime_token = ctx.runtime_token;
    let owner = ctx.owner();
    let context = Arc::new(PluginImageContext {
        storage_dir: ctx.storage_dir.clone(),
        plugin_dir: ctx.dir.clone(),
        config_dir: ctx.config_dir.clone(),
        allow_ardia_data: ctx.effective.ardia_data,
        allow_arbitrary_fs,
        budget,
        file_limiter,
    });
    Arc::new(move |kind| match kind {
        ImageKind::Asset(asset) => Some(ImageSource::from(asset)),
        ImageKind::Inline(image) => Some(custom_source(
            owner.clone(),
            PluginImageSource {
                runtime_token,
                request: PluginImageRequest::Inline(image),
                context: Arc::clone(&context),
            },
        )),
        ImageKind::Uri(uri) => {
            let allowed = net_hosts.as_ref()?;
            let parsed = url::Url::parse(uri.as_ref()).ok()?;
            if !matches!(parsed.scheme(), "http" | "https") {
                return None;
            }
            if !allowed.is_empty()
                && !parsed
                    .host_str()
                    .is_some_and(|host| allowed.iter().any(|entry| net_host_matches(host, entry)))
            {
                return None;
            }
            Some(custom_source(
                owner.clone(),
                PluginImageSource {
                    runtime_token,
                    request: PluginImageRequest::Uri(uri),
                    context: Arc::clone(&context),
                },
            ))
        }
        ImageKind::File(path) => {
            if !allow_fs {
                return None;
            }
            Some(custom_source(
                owner.clone(),
                PluginImageSource {
                    runtime_token,
                    request: PluginImageRequest::File(path),
                    context: Arc::clone(&context),
                },
            ))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_png(width: u32, height: u32) -> Vec<u8> {
        let mut out = Vec::new();
        image::RgbaImage::new(width, height)
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn net_host_matcher_honors_exact_wildcard_and_origin_entries() {
        assert!(net_host_matches("cdn.example.com", "cdn.example.com"));
        assert!(net_host_matches(
            "CDN.EXAMPLE.COM",
            "https://cdn.example.com/assets"
        ));
        assert!(net_host_matches("img.cdn.example.com", "*.cdn.example.com"));
        assert!(net_host_matches("cdn.example.com", "*.cdn.example.com"));
        assert!(!net_host_matches(
            "evilcdn.example.com",
            "*.cdn.example.com"
        ));
        assert!(!net_host_matches("127.0.0.1", "cdn.example.com"));
        assert!(net_host_matches("anything.example", "*"));
    }

    #[test]
    fn bounded_file_loader_enforces_guard_regular_file_and_byte_cap() {
        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().join("data");
        let storage_dir = data_dir.join("PluginStorage").join("demo");
        let plugin_dir = data_dir.join("Plugins").join("demo");
        let config_dir = dir.path().join("config");
        let allowed_dir = dir.path().join("pictures");
        for path in [&storage_dir, &plugin_dir, &config_dir, &allowed_dir] {
            std::fs::create_dir_all(path).unwrap();
        }
        let png = sample_png(8, 8);
        let ok_file = allowed_dir.join("ok.png");
        std::fs::write(&ok_file, &png).unwrap();
        let big_file = allowed_dir.join("big.bin");
        std::fs::write(&big_file, vec![0u8; 256]).unwrap();

        let roots = fs_guard::ProtectedRoots {
            storage_dir: &storage_dir,
            plugin_dir: &plugin_dir,
            config_dir: &config_dir,
            allow_ardia_data: false,
            allow_arbitrary_fs: true,
        };
        let loaded = load_bounded_file_bytes(&ok_file, &roots, 4096).unwrap();
        assert_eq!(loaded, png);
        assert!(load_bounded_file_bytes(&big_file, &roots, 128).is_err());
        assert!(load_bounded_file_bytes(&allowed_dir, &roots, 4096).is_err());

        let grants_file = data_dir.join("PluginsV3").join("grants.json");
        std::fs::create_dir_all(grants_file.parent().unwrap()).unwrap();
        std::fs::write(&grants_file, b"{}").unwrap();
        assert!(load_bounded_file_bytes(&grants_file, &roots, 4096).is_err());
    }

    #[test]
    fn plugin_image_budget_caps_total_decoded_bytes_and_releases_per_token() {
        let budget = PluginImageBudget::new(2048);
        let first_key = PluginImageKey::Inline(1, 10);
        let first = budget.try_reserve(1, 1024).unwrap();
        first.commit(Some(first_key.clone()));
        assert_eq!(budget.used(), 1024);
        {
            let _uncommitted = budget.try_reserve(1, 1024).unwrap();
            assert_eq!(budget.used(), 2048);
            assert!(budget.try_reserve(2, 1).is_err());
        }
        assert_eq!(budget.used(), 1024);

        let mut resizable = budget.try_reserve(2, 512).unwrap();
        resizable.adjust(256).unwrap();
        resizable.commit(Some(PluginImageKey::Inline(2, 20)));
        assert_eq!(budget.used(), 1280);
        assert!(budget.try_reserve(2, 1024).is_err());

        budget.release_key(&first_key);
        assert_eq!(budget.used(), 256);
        budget.release_token(2);
        assert_eq!(budget.used(), 0);
        assert!(budget.try_reserve(2, 2048).is_ok());
    }

    #[test]
    fn owner_image_cache_drops_inline_bytes_and_evicts_oldest_over_cap() {
        let budget = PluginImageBudget::new(4096);
        let context = Arc::new(PluginImageContext {
            storage_dir: PathBuf::from("/tmp"),
            plugin_dir: PathBuf::from("/tmp"),
            config_dir: PathBuf::from("/tmp"),
            allow_ardia_data: false,
            allow_arbitrary_fs: false,
            budget,
            file_limiter: ImageFetchLimiter::new(1),
        });
        let img1 = Arc::new(Image::from_bytes(ImageFormat::Png, sample_png(4, 4)));
        let img2 = Arc::new(Image::from_bytes(ImageFormat::Png, sample_png(5, 5)));
        let img3 = Arc::new(Image::from_bytes(ImageFormat::Png, sample_png(6, 6)));
        let src1 = PluginImageSource {
            runtime_token: 1,
            request: PluginImageRequest::Inline(Arc::clone(&img1)),
            context: Arc::clone(&context),
        };
        let src2 = PluginImageSource {
            runtime_token: 1,
            request: PluginImageRequest::Inline(Arc::clone(&img2)),
            context: Arc::clone(&context),
        };
        let src3 = PluginImageSource {
            runtime_token: 1,
            request: PluginImageRequest::Inline(Arc::clone(&img3)),
            context: Arc::clone(&context),
        };

        let t0 = Instant::now();
        let min_age = MIN_IMAGE_EVICT_AGE;
        let view = EntityId::from(1);
        let other = EntityId::from(2);
        let mut cache = OwnerImageCache::default();
        cache.set_view_images(view, HashSet::from([src1.key(), src3.key()]));
        assert!(matches!(
            cache.record(&src1, 2, t0, min_age),
            RecordOutcome::Accepted(evicted) if evicted.is_empty()
        ));
        assert_eq!(Arc::strong_count(&img1), 2);
        let handle1 = src1.removal_handle();
        assert!(handle1 == src1);
        drop(src1);
        assert_eq!(Arc::strong_count(&img1), 1);

        assert!(matches!(
            cache.record(&src2, 2, t0, min_age),
            RecordOutcome::Accepted(evicted) if evicted.is_empty()
        ));
        let t_swap = t0 + Duration::from_millis(500);
        assert!(matches!(
            cache.record(&src3, 2, t_swap, min_age),
            RecordOutcome::Full
        ));
        assert_eq!(
            cache.retry_wait(t_swap, min_age, 1),
            Some(Duration::from_millis(1500))
        );
        assert_eq!(cache.retry_wait(t_swap, min_age, 2), None);
        assert!(!cache.retry_due(0));
        assert!(cache.retry_due(1));
        assert_eq!(cache.retry_wait(t_swap, min_age, 2), None);

        let t_later = t0 + Duration::from_secs(3);
        assert!(matches!(
            cache.record(&src3, 2, t_later, min_age),
            RecordOutcome::Accepted(evicted) if evicted.as_slice() == std::slice::from_ref(&src2)
        ));
        cache.set_view_images(other, HashSet::from([handle1.key()]));
        assert!(matches!(
            cache.record(&src2, 2, t_later, min_age),
            RecordOutcome::Full
        ));
        assert!(cache.fully_pinned);
        cache.set_view_images(other, HashSet::from([handle1.key()]));
        assert!(cache.fully_pinned);
        assert!(matches!(
            cache.record(&src2, 2, t_later, min_age),
            RecordOutcome::Full
        ));
        assert_eq!(cache.retry_wait(t_later, min_age, 2), None);
        cache.set_view_images(view, HashSet::from([src3.key()]));
        assert!(!cache.fully_pinned);
        assert_eq!(cache.retry_wait(t_later, min_age, 2), None);
        cache.set_view_images(other, HashSet::new());
        assert_eq!(cache.retry_wait(t_later, min_age, 2), Some(Duration::ZERO));
        assert!(!cache.retry_due(1));
        assert!(cache.retry_due(2));
        assert!(matches!(
            cache.record(&src2, 2, t_later, min_age),
            RecordOutcome::Accepted(evicted) if evicted == [handle1]
        ));
    }
}
