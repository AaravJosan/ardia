const root = document.getElementById("root");
const VERIFY_EMAIL = "verify your email address with the link in your inbox, then sign in again to finish setting up your vault";

let snapshot = null;
let query = "";
let selectedId = null;
let selectedDetail = null;
let draft = null;
let localError = null;
let unlockPassword = "";
let reauthPassword = "";
let port = null;

function el(tag, attrs = {}, children = []) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs)) {
    if (value === null || value === undefined || value === false) continue;
    if (key === "className") node.className = value;
    else if (key === "text") node.textContent = value;
    else if (key.startsWith("on") && typeof value === "function") node.addEventListener(key.slice(2).toLowerCase(), value);
    else if (key === "value") node.value = value;
    else if (key === "disabled") node.disabled = Boolean(value);
    else node.setAttribute(key, String(value));
  }
  for (const child of Array.isArray(children) ? children : [children]) {
    if (child !== null && child !== undefined && child !== false) {
      node.appendChild(typeof child === "string" ? document.createTextNode(child) : child);
    }
  }
  return node;
}

function button(label, onClick, variant = "") {
  const cls = variant ? `btn btn-${variant}` : "btn";
  return el("button", { type: "button", className: cls, text: label, onClick });
}

async function callUi(action, params = {}) {
  try {
    const reply = await chrome.runtime.sendMessage({ channel: "ui", action, params });
    if (reply && reply.ok && reply.view) {
      localError = null;
      applySnapshot(reply);
    } else if (reply && reply.ok === false && reply.reason) {
      localError = reply.reason;
      render();
    }
    return reply;
  } catch {
    localError = "Cloud Vault isn't available right now.";
    render();
    return null;
  }
}

function applySnapshot(next) {
  const prevPhase = snapshot?.view?.phase;
  snapshot = next;
  if (next.view.phase !== "unlocked") {
    selectedId = null;
    selectedDetail = null;
    draft = null;
    query = "";
  }
  if (prevPhase !== next.view.phase) {
    unlockPassword = "";
    reauthPassword = "";
  }
  if (selectedId && !next.items.some((item) => item.id === selectedId)) {
    selectedId = null;
    selectedDetail = null;
  }
  render();
}

async function refreshState() {
  await callUi("state", { query });
}

async function selectItem(id) {
  if (selectedId === id) {
    selectedId = null;
    selectedDetail = null;
    render();
    return;
  }
  selectedId = id;
  selectedDetail = null;
  draft = null;
  render();
  const reply = await callUi("item", { id });
  if (reply && reply.ok && reply.item && selectedId === id) {
    selectedDetail = reply.item;
    render();
  }
}

function openPluginSettings() {
  callUi("openSettings").catch(() => {});
}

function openExtensionOptions() {
  if (chrome.runtime && typeof chrome.runtime.openOptionsPage === "function") {
    chrome.runtime.openOptionsPage();
  }
}

function renderStatus() {
  const view = snapshot?.view;
  const lines = [];
  if (view?.busy) lines.push(el("div", { className: "status-line", text: `${view.busy}…` }));
  if (view?.error) lines.push(el("div", { className: "status-error", text: view.error }));
  if (localError) lines.push(el("div", { className: "status-error", text: localError }));
  if (view?.notice) lines.push(el("div", { className: "status-line", text: view.notice }));
  if (view && view.damaged > 0) {
    lines.push(el("div", { className: "status-error", text: `${view.damaged} item${view.damaged === 1 ? "" : "s"} failed their integrity check and are hidden` }));
  }
  if (snapshot && !snapshot.companionReady) {
    lines.push(el("div", { className: "status-line", text: "Connecting to Cloud Vault…" }));
  }
  if (lines.length === 0) return null;
  return el("div", { className: "status-bar" }, lines);
}

function renderSignedOut() {
  const unverified = snapshot?.view?.error === VERIFY_EMAIL;
  return el("div", { className: "empty-card" }, [
    el("img", { className: "badge-icon", src: "icons/icon-128.png", alt: "Cloud Vault" }),
    el("div", { className: "title", text: "Sign in to Cloud Vault" }),
    el("div", {
      className: "subtitle",
      style: "white-space:normal",
      text: "Sign in or create your encrypted vault in Cloud Vault's plugin settings. Your master password never leaves this Mac.",
    }),
    el("div", { className: "actions" }, [
      button("Open Plugin Settings", openPluginSettings, "primary"),
      button("Extension Options", openExtensionOptions),
      unverified ? button("Resend Verification", () => callUi("resendVerification", { email: snapshot?.view?.email || "" })) : null,
    ]),
  ]);
}

function renderLocked() {
  const submit = async (event) => {
    event?.preventDefault();
    const password = unlockPassword;
    unlockPassword = "";
    await callUi("unlock", { password });
  };
  const input = el("input", {
    className: "input",
    type: "password",
    placeholder: "Master password",
    autocomplete: "current-password",
    value: unlockPassword,
    onInput: (event) => {
      unlockPassword = event.target.value;
    },
  });
  return el("form", { className: "card", onSubmit: submit }, [
    el("div", { className: "title", text: "Cloud Vault is locked" }),
    el("div", { className: "subtitle", text: snapshot.view.email || snapshot.view.server }),
    input,
    el("div", { className: "actions" }, [
      el("button", { type: "submit", className: "btn btn-primary", text: "Unlock" }),
      button("Settings", openPluginSettings),
    ]),
  ]);
}

function renderReauthBanner() {
  const submit = async (event) => {
    event.preventDefault();
    const password = reauthPassword;
    reauthPassword = "";
    await callUi("reauthenticate", { password });
  };
  return el("form", { className: "banner", onSubmit: submit }, [
    el("div", { className: "status-error", text: "Session expired — sign in again to resume sync. Changes stay on this Mac until then." }),
    el("input", {
      className: "input",
      type: "password",
      placeholder: "Master password",
      autocomplete: "current-password",
      value: reauthPassword,
      onInput: (event) => {
        reauthPassword = event.target.value;
      },
    }),
    el("div", { className: "actions" }, [el("button", { type: "submit", className: "btn btn-primary", text: "Sign In Again" })]),
  ]);
}

function renderCaptures() {
  const captures = snapshot.view.captures || [];
  if (captures.length === 0) return null;
  return el(
    "div",
    { className: "banner" },
    captures.map((capture) => {
      const host = capture.origin.replace(/^https?:\/\//, "");
      return el("div", { className: "capture-row" }, [
        el("div", { className: "capture-text", text: `${capture.updates ? "Update" : "Save"} ${capture.username || "login"} for ${host}?` }),
        el("div", { className: "actions" }, [
          button("Save", () => callUi("saveCapture", { origin: capture.origin, username: capture.username }), "primary"),
          button("Not Now", () => callUi("dismissCapture", { origin: capture.origin, username: capture.username })),
        ]),
      ]);
    }),
  );
}

function renderRow(summary, siteMatch) {
  const row = el(
    "div",
    {
      className: summary.id === selectedId ? "row selected" : "row",
      onClick: () => selectItem(summary.id),
    },
    [
      el("div", { className: "row-main" }, [
        el("div", { className: "row-title", text: summary.title }),
        el("div", { className: "row-sub", text: summary.subtitle || summary.kind }),
      ]),
      siteMatch && summary.kind === "login"
        ? button(
            "Fill",
            (event) => {
              event.stopPropagation();
              callUi("fill", { itemId: summary.id });
            },
            "primary",
          )
        : null,
    ],
  );
  return row;
}

function renderDetail() {
  if (!selectedDetail) {
    return el("div", { className: "drawer" }, [el("div", { className: "subtitle", text: "Loading…" })]);
  }
  const item = selectedDetail;
  const isLogin = item.kind === "login";
  return el("div", { className: "drawer" }, [
    el("div", { className: "title", text: item.title }),
    isLogin && item.urls.length > 0 ? el("div", { className: "subtitle", text: item.urls.join(", ") }) : null,
    el("div", { className: "actions" }, [
      isLogin ? button("Fill", () => callUi("fill", { itemId: item.id }), "primary") : null,
      isLogin ? button("Copy Username", () => callUi("copy", { itemId: item.id, field: "username" })) : null,
      isLogin ? button("Copy Password", () => callUi("copy", { itemId: item.id, field: "password" })) : null,
      isLogin && item.hasTotp ? button("Copy Code", () => callUi("copy", { itemId: item.id, field: "totp" })) : null,
      item.kind === "card" ? button("Copy Number", () => callUi("copy", { itemId: item.id, field: "number" })) : null,
      item.kind === "card" ? button("Copy Code", () => callUi("copy", { itemId: item.id, field: "code" })) : null,
      isLogin && item.draft
        ? button("Edit", () => {
            draft = { ...item.draft };
            render();
          })
        : null,
      button(
        "Delete",
        async () => {
          const id = item.id;
          selectedId = null;
          selectedDetail = null;
          await callUi("remove", { itemId: id });
        },
        "danger",
      ),
    ]),
  ]);
}

function renderEditor() {
  const save = async (event) => {
    event.preventDefault();
    const current = draft;
    const reply = await callUi("save", current);
    if (reply && reply.savedId) {
      draft = null;
      selectedId = reply.savedId;
      selectedDetail = null;
      const detail = await callUi("item", { id: reply.savedId });
      if (detail && detail.ok && detail.item) selectedDetail = detail.item;
      render();
    }
  };
  const field = (key, placeholder, type = "text") =>
    el("input", {
      className: "input",
      type,
      placeholder,
      value: draft[key] || "",
      onInput: (event) => {
        draft = { ...draft, [key]: event.target.value };
      },
    });
  return el("form", { className: "drawer", onSubmit: save }, [
    el("div", { className: "title", text: draft.id ? "Edit Login" : "New Login" }),
    field("title", "Title"),
    field("url", "https://example.com"),
    field("username", "Username or email"),
    field("password", "Password", "password"),
    field("totp", "Verification code setup (otpauth:// or key)"),
    el("div", { className: "actions" }, [
      el("button", { type: "submit", className: "btn btn-primary", text: "Save" }),
      button("Generate", async () => {
        const reply = await callUi("generate");
        if (reply && reply.ok && typeof reply.password === "string" && draft) {
          draft = { ...draft, password: reply.password };
          render();
        }
      }),
      button("Cancel", () => {
        draft = null;
        render();
      }),
    ]),
  ]);
}

function renderUnlocked() {
  const forSiteSet = new Set(snapshot.forSite || []);
  const items = snapshot.items || [];
  const siteItems = !query ? items.filter((item) => forSiteSet.has(item.id)) : [];
  const otherItems = !query ? items.filter((item) => !forSiteSet.has(item.id)) : items;
  const listChildren = [];
  if (siteItems.length > 0 && snapshot.activeHost) {
    listChildren.push(el("div", { className: "section-label", text: `For ${snapshot.activeHost}` }));
    for (const item of siteItems) listChildren.push(renderRow(item, true));
    if (otherItems.length > 0) listChildren.push(el("div", { className: "section-label", text: "All items" }));
  }
  for (const item of otherItems) listChildren.push(renderRow(item, forSiteSet.has(item.id)));
  if (items.length === 0) {
    listChildren.push(el("div", { className: "empty-list", text: query ? "Nothing matches." : "Your vault is empty." }));
  }

  const searchInput = el("input", {
    className: "input",
    type: "search",
    placeholder: "Search logins, cards and notes",
    value: query,
    onInput: (event) => {
      query = event.target.value;
      refreshState().catch(() => {});
    },
  });

  const nodes = [
    el("div", { className: "topbar" }, [
      el("div", { className: "title-block" }, [
        el("div", { className: "title", text: "Cloud Vault" }),
        el("div", { className: "subtitle", text: snapshot.syncText || snapshot.view.email }),
      ]),
      el("div", { className: "actions" }, [
        button("Sync", () => callUi("sync")),
        button("Lock", () => callUi("lock")),
        button("Settings", openPluginSettings),
      ]),
    ]),
    snapshot.view.sessionExpired ? renderReauthBanner() : null,
    renderCaptures(),
    el("div", { className: "search-wrap" }, [searchInput]),
    el("div", { className: "list" }, listChildren),
    draft
      ? renderEditor()
      : selectedId
        ? renderDetail()
        : el("div", { className: "footer" }, [
            button(
              "New Login",
              () => {
                const defaultUrl =
                  snapshot.activeUrl && /^https:/.test(snapshot.activeUrl) && snapshot.activeHost ? `https://${snapshot.activeHost}` : "";
                draft = { title: "", url: defaultUrl, username: "", password: "", totp: "" };
                selectedId = null;
                selectedDetail = null;
                render();
              },
              "primary",
            ),
          ]),
  ];
  return nodes;
}

function render() {
  const activeTag = document.activeElement?.tagName;
  const activePlaceholder = document.activeElement?.getAttribute("placeholder");
  const activeSelectionStart = document.activeElement?.selectionStart;
  const activeSelectionEnd = document.activeElement?.selectionEnd;

  root.replaceChildren();
  if (!snapshot) {
    root.appendChild(el("div", { className: "card" }, [el("div", { className: "subtitle", text: "Connecting to Cloud Vault…" })]));
    const status = renderStatus();
    if (status) root.appendChild(status);
    return;
  }

  const phase = snapshot.view.phase;
  if (phase === "signedOut") {
    root.appendChild(renderSignedOut());
  } else if (phase === "locked") {
    root.appendChild(renderLocked());
  } else {
    for (const node of renderUnlocked()) {
      if (node) root.appendChild(node);
    }
  }
  const status = renderStatus();
  if (status) root.appendChild(status);

  if (activeTag === "INPUT" && activePlaceholder) {
    const match = root.querySelector(`input[placeholder="${CSS.escape(activePlaceholder)}"]`);
    if (match) {
      match.focus();
      if (typeof activeSelectionStart === "number" && typeof activeSelectionEnd === "number") {
        try {
          match.setSelectionRange(activeSelectionStart, activeSelectionEnd);
        } catch {}
      }
    }
  }
}

function connectPort() {
  try {
    port = chrome.runtime.connect({ name: "cloud-vault-ui" });
    port.onMessage.addListener((message) => {
      if (message && message.type === "state" && message.payload && message.payload.view) {
        if (query) refreshState().catch(() => {});
        else applySnapshot(message.payload);
      }
    });
    port.onDisconnect.addListener(() => {
      port = null;
      setTimeout(connectPort, 1000);
    });
  } catch {}
}

connectPort();
refreshState().catch(() => {});
