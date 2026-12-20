pub mod auth;
pub mod billing;
pub mod blobs;
pub mod cache;
pub mod config;
pub mod http;
pub mod hub;
pub mod pg_pool;
pub mod rate;
pub mod store;

use crate::blobs::BlobStore;
use crate::cache::PubKeyCache;
use crate::config::RelayConfig;
use crate::http::{AppState, router};
use crate::hub::{Hub, ServerFrame};
use crate::store::RelayStore;
use futures::StreamExt;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_postgres::AsyncMessage;

pub async fn build_state(config: RelayConfig) -> Result<AppState, Box<dyn std::error::Error>> {
    let blobs = match &config.objects_url {
        Some(url) => BlobStore::seaweed(url.clone())?,
        None => BlobStore::memory(),
    };
    let hub = Arc::new(Hub::new());
    let pubkey_cache = Arc::new(PubKeyCache::default());
    let replica_id = uuid::Uuid::new_v4().to_string();
    let store = match &config.database_url {
        Some(url) => {
            spawn_pg_notify_listener(
                url.clone(),
                replica_id.clone(),
                Arc::clone(&hub),
                Arc::clone(&pubkey_cache),
            );
            RelayStore::postgres(url, blobs, config.clone(), replica_id).await?
        }
        None => RelayStore::memory(blobs, config.clone()),
    };
    Ok(AppState::with_cache(config, store, hub, pubkey_cache))
}

fn spawn_pg_notify_listener(
    database_url: String,
    replica_id: String,
    hub: Arc<Hub>,
    pubkey_cache: Arc<PubKeyCache>,
) {
    tokio::spawn(async move {
        loop {
            match tokio_postgres::connect(&database_url, tokio_postgres::NoTls).await {
                Ok((client, mut conn)) => {
                    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                    tokio::spawn(async move {
                        let mut stream = futures::stream::poll_fn(move |cx| conn.poll_message(cx));
                        while let Some(item) = stream.next().await {
                            match item {
                                Ok(AsyncMessage::Notification(n)) => {
                                    let _ =
                                        tx.send((n.channel().to_owned(), n.payload().to_owned()));
                                }
                                Ok(_) => {}
                                Err(_) => break,
                            }
                        }
                    });
                    if client
                        .batch_execute("LISTEN ardia_sync_op; LISTEN ardia_sync_ctrl;")
                        .await
                        .is_ok()
                    {
                        while let Some((channel, payload)) = rx.recv().await {
                            let Ok(val) = serde_json::from_str::<serde_json::Value>(&payload)
                            else {
                                continue;
                            };
                            if val.get("o").and_then(|v| v.as_str()) == Some(replica_id.as_str()) {
                                continue;
                            }
                            if channel == "ardia_sync_op" {
                                dispatch_op_notify(&hub, &val);
                            } else if channel == "ardia_sync_ctrl" {
                                dispatch_ctrl_notify(&hub, &pubkey_cache, &val);
                            }
                        }
                    }
                }
                Err(err) => {
                    tracing::warn!("postgres notify listener reconnect: {err}");
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
    });
}

fn dispatch_op_notify(hub: &Hub, val: &serde_json::Value) {
    if let (Some(chain_tag), Some(scope_tag), Some(server_seq), Some(file_id), Some(device_id)) = (
        val.get("c").and_then(|v| v.as_str()),
        val.get("s").and_then(|v| v.as_str()),
        val.get("q").and_then(|v| v.as_i64()),
        val.get("f").and_then(|v| v.as_str()),
        val.get("d").and_then(|v| v.as_str()),
    ) {
        hub.broadcast_except(
            chain_tag,
            Some(device_id),
            ServerFrame::Op {
                scope_tag: scope_tag.to_owned(),
                server_seq,
                file_id: file_id.to_owned(),
                device_id: device_id.to_owned(),
                client_seq: val.get("cs").and_then(|v| v.as_i64()).unwrap_or(0),
                sha256: val
                    .get("h")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_owned(),
                size_bytes: val.get("sz").and_then(|v| v.as_i64()).unwrap_or(0),
                key_epoch: val.get("ke").and_then(|v| v.as_i64()).unwrap_or(1),
                inline_b64: val.get("b").and_then(|v| v.as_str()).map(str::to_owned),
            },
        );
    }
}

fn dispatch_ctrl_notify(hub: &Hub, pubkey_cache: &PubKeyCache, val: &serde_json::Value) {
    let Some(kind) = val.get("t").and_then(|v| v.as_str()) else {
        return;
    };
    let Some(chain_tag) = val.get("c").and_then(|v| v.as_str()) else {
        return;
    };
    match kind {
        "revoke" => {
            if let Some(device_id) = val.get("d").and_then(|v| v.as_str()) {
                pubkey_cache.evict(chain_tag, device_id);
                hub.disconnect_device(chain_tag, device_id);
            }
        }
        "key_changed" => {
            if let Some(device_id) = val.get("d").and_then(|v| v.as_str()) {
                pubkey_cache.evict(chain_tag, device_id);
            }
        }
        "key_rotated" => {
            if let Some(key_epoch) = val.get("ke").and_then(|v| v.as_i64()) {
                hub.broadcast_except(chain_tag, None, ServerFrame::KeyRotated { key_epoch });
            }
        }
        "compacted" => {
            if let (Some(scope_tag), Some(floor_seq), Some(snapshot_id)) = (
                val.get("s").and_then(|v| v.as_str()),
                val.get("f").and_then(|v| v.as_i64()),
                val.get("id").and_then(|v| v.as_str()),
            ) {
                let exclude = val.get("d").and_then(|v| v.as_str());
                hub.broadcast_except(
                    chain_tag,
                    exclude,
                    ServerFrame::Compacted {
                        scope_tag: scope_tag.to_owned(),
                        floor_seq,
                        snapshot_id: snapshot_id.to_owned(),
                    },
                );
            }
        }
        _ => {}
    }
}

pub async fn bind_and_serve(
    state: AppState,
) -> Result<(SocketAddr, tokio::task::JoinHandle<()>), std::io::Error> {
    let bind_addr = format!("{}:{}", state.config.host, state.config.port);
    let listener = TcpListener::bind(&bind_addr).await?;
    let addr = listener.local_addr()?;
    let app = router(state);
    let handle = tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await;
    });
    Ok((addr, handle))
}
