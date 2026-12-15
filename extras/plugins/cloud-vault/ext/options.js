const root = document.getElementById("root");
const VERIFY_EMAIL = "verify your email address with the link in your inbox, then sign in again to finish setting up your vault";
const IDLE_CHOICES = [5, 15, 30, 60];

let snapshot = null;
let serverValue = "";
let emailValue = "";
let passwordValue = "";
let serverEdited = false;
let emailEdited = false;
let devices = null;
let localError = null;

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

function applySnapshot(next) {
  snapshot = next;
  if (!serverEdited) serverValue = next.view.server || "";
  if (!emailEdited) emailValue = next.view.email || "";
  if (next.view.phase !== "unlocked") devices = null;
  render();
}

async function callUi(action, params = {}) {
  try {
    const reply = await chrome.runtime.sendMessage({ channel: "ui", action, params });
    if (reply && reply.ok && reply.view) {
      localError = null;
      if (Array.isArray(reply.devices)) devices = reply.devices;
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

function renderStatus() {
  const view = snapshot?.view;
  const lines = [];
  if (view?.busy) lines.push(el("div", { className: "status-line", text: `${view.busy}…` }));
  if (view?.error) lines.push(el("div", { className: "status-error", text: view.error }));
  if (localError) lines.push(el("div", { className: "status-error", text: localError }));
  if (view?.notice) lines.push(el("div", { className: "status-line", text: view.notice }));
  if (snapshot && !snapshot.companionReady) {
    lines.push(el("div", { className: "status-line", text: "Connecting to Cloud Vault…" }));
  }
  if (lines.length === 0) return null;
  return el("div", { className: "status-bar", style: "padding:0" }, lines);
}

function renderSignIn() {
  const submit = async (create) => {
    const password = passwordValue;
    passwordValue = "";
    await callUi(create ? "signUp" : "signIn", { server: serverValue, email: emailValue, password });
  };
  const unverified = snapshot?.view?.error === VERIFY_EMAIL;
  return el(
    "form",
    {
      className: "options-card",
      onSubmit: (event) => {
        event.preventDefault();
        submit(false);
      },
    },
    [
      el("div", { className: "title", text: "Sign in to Cloud Vault" }),
      el("div", {
        className: "subtitle",
        style: "white-space:normal",
        text: "Your master password never leaves this Mac. The server only stores ciphertext.",
      }),
      el("div", {}, [
        el("div", { className: "field-label", text: "Server" }),
        el("input", {
          className: "input",
          type: "url",
          placeholder: "https://ardia.dev",
          value: serverValue,
          onInput: (event) => {
            serverValue = event.target.value;
            serverEdited = true;
          },
        }),
      ]),
      el("div", {}, [
        el("div", { className: "field-label", text: "Email" }),
        el("input", {
          className: "input",
          type: "email",
          placeholder: "you@example.com",
          value: emailValue,
          onInput: (event) => {
            emailValue = event.target.value;
            emailEdited = true;
          },
        }),
      ]),
      el("div", {}, [
        el("div", { className: "field-label", text: "Master password" }),
        el("input", {
          className: "input",
          type: "password",
          placeholder: "Master password",
          autocomplete: "current-password",
          value: passwordValue,
          onInput: (event) => {
            passwordValue = event.target.value;
          },
        }),
      ]),
      el("div", { className: "actions" }, [
        el("button", { type: "submit", className: "btn btn-primary", text: "Sign In" }),
        button("Create Vault", () => submit(true)),
        unverified ? button("Resend Verification Email", () => callUi("resendVerification", { email: emailValue })) : null,
      ]),
    ],
  );
}

function renderAccount() {
  const view = snapshot.view;
  const locked = view.phase === "locked";
  const unlock = async (event) => {
    event.preventDefault();
    const password = passwordValue;
    passwordValue = "";
    await callUi(view.sessionExpired ? "reauthenticate" : "unlock", { password });
  };
  const children = [
    el("div", { className: "title", text: view.email || "Signed in" }),
    el("div", { className: "subtitle", text: `${view.server} · ${locked ? "Locked" : snapshot.syncText}` }),
  ];
  if (locked || view.sessionExpired) {
    children.push(
      el("form", { className: "actions", style: "flex-direction:column;align-items:stretch", onSubmit: unlock }, [
        view.sessionExpired ? el("div", { className: "status-error", text: "Session expired — sign in again to resume sync." }) : null,
        el("input", {
          className: "input",
          type: "password",
          placeholder: "Master password",
          autocomplete: "current-password",
          value: passwordValue,
          onInput: (event) => {
            passwordValue = event.target.value;
          },
        }),
        el("div", { className: "actions" }, [
          el("button", { type: "submit", className: "btn btn-primary", text: view.sessionExpired ? "Sign In Again" : "Unlock" }),
          button("Sign Out", () => callUi("signOut"), "danger"),
        ]),
      ]),
    );
  } else {
    children.push(
      el("div", { className: "actions" }, [
        button("Sync Now", () => callUi("sync")),
        button("Lock", () => callUi("lock")),
        button("Devices", () => callUi("devices")),
        button("Sign Out", () => callUi("signOut"), "danger"),
      ]),
    );
  }
  if (devices && !locked) {
    children.push(el("div", { className: "field-label", style: "margin-top:6px", text: "Signed-in devices" }));
    if (devices.length === 0) {
      children.push(el("div", { className: "subtitle", text: "No active sessions found." }));
    } else {
      for (const device of devices) {
        children.push(
          el("div", { className: "device-row" }, [
            el("div", { className: "row-main" }, [
              el("div", { className: "row-title", text: device.userAgent || "Ardia browser" }),
              el("div", { className: "row-sub", text: device.current ? "This device" : device.ipAddress || "Active session" }),
            ]),
            device.current ? null : button("Revoke", () => callUi("revokeDevice", { id: device.id }), "danger"),
          ]),
        );
      }
    }
  }
  return el("div", { className: "options-card" }, children);
}

function renderIdleCard() {
  const view = snapshot.view;
  return el("div", { className: "options-card" }, [
    el("div", { className: "title", text: "Auto-lock" }),
    el("div", { className: "subtitle", text: "Lock Cloud Vault automatically after inactivity." }),
    el(
      "div",
      { className: "actions" },
      IDLE_CHOICES.map((minutes) =>
        button(`${minutes} min`, () => callUi("configure", { server: view.server, idleMinutes: minutes }), view.idleMinutes === minutes ? "primary" : ""),
      ),
    ),
  ]);
}

function render() {
  root.replaceChildren();
  root.appendChild(
    el("div", { className: "title-block" }, [
      el("div", { className: "title", style: "font-size:18px", text: "Cloud Vault Settings" }),
      el("div", { className: "subtitle", text: "Account, sync server, and auto-lock settings." }),
    ]),
  );
  if (!snapshot) {
    root.appendChild(el("div", { className: "subtitle", text: "Connecting to Cloud Vault…" }));
    const status = renderStatus();
    if (status) root.appendChild(status);
    return;
  }
  root.appendChild(snapshot.view.phase === "signedOut" ? renderSignIn() : renderAccount());
  root.appendChild(renderIdleCard());
  const status = renderStatus();
  if (status) root.appendChild(status);
}

try {
  const port = chrome.runtime.connect({ name: "cloud-vault-ui" });
  port.onMessage.addListener((message) => {
    if (message && message.type === "state" && message.payload && message.payload.view) {
      applySnapshot(message.payload);
    }
  });
} catch {}

callUi("state").catch(() => {});
