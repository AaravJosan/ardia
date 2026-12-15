import type { Controller, CopyField } from "./controller.ts";
import { draftOf, loginFromDraft, submitSignIn } from "./editor.ts";
import type { Draft } from "./editor.ts";
import type { Login } from "./items.ts";
import { hostLabel, syncLabel } from "./mask.ts";
import type { CryptoQueue } from "./rpc.ts";

export type BridgeMessage = {
  client: number;
  topic: string;
  payload: unknown;
  source: "background" | "content" | "main";
  requestId: number | null;
};

export type BridgeOut = {
  reply(client: number, requestId: number, payload: unknown): void;
  notify(title: string, body: string): void;
  offerFill?(itemId: string): void;
  openSettings?(): void;
  activeUrl?(): string | null;
};

const MAX_PANEL_ROWS = 200;
const COPY_FIELDS = new Set<CopyField>(["username", "password", "totp", "number", "code"]);

function fields(payload: unknown): Record<string, unknown> {
  return payload && typeof payload === "object" && !Array.isArray(payload) ? (payload as Record<string, unknown>) : {};
}

function text(value: unknown): string {
  return typeof value === "string" ? value : "";
}

export function panelSnapshot(controller: Controller, queue: CryptoQueue, activeUrl: string | null, query = "") {
  const view = controller.view();
  return {
    ok: true,
    view,
    syncText: syncLabel(view.lastSyncAt, view.pending, controller.deps.now()),
    companionReady: queue.ready,
    activeUrl,
    activeHost: hostLabel(activeUrl),
    forSite: activeUrl ? controller.broker.matches(activeUrl).map(({ item }) => item.id) : [],
    items: controller.list(query).slice(0, MAX_PANEL_ROWS),
  };
}

export async function handleMessage(event: BridgeMessage, controller: Controller, queue: CryptoQueue, out: BridgeOut): Promise<void> {
  if (event.source !== "background") {
    if (event.requestId !== null) out.reply(event.client, event.requestId, { ok: false, reason: "Cloud Vault only answers its companion" });
    return;
  }
  const payload = fields(event.payload);
  const answer = (value: unknown) => {
    if (event.requestId !== null) out.reply(event.client, event.requestId, value);
  };
  const currentUrl = () => out.activeUrl?.() ?? controller.deps.activeUrl();
  const snapshot = (query = "") => panelSnapshot(controller, queue, currentUrl(), query);
  switch (event.topic) {
    case "crypto.wait":
      if (event.requestId !== null) queue.wait(event.client, event.requestId);
      return;
    case "crypto.result":
      queue.result(event.client, event.payload);
      return;
    case "tick":
      queue.expire();
      await controller.tick();
      return;
    case "autofill.query":
      answer(controller.broker.query(payload.sender));
      return;
    case "autofill.fill": {
      const filled = await controller.broker.fill(payload.sender, payload.itemId);
      controller.touch();
      answer(filled);
      return;
    }
    case "autofill.capture": {
      const captured = controller.broker.capture(payload.sender, payload.username, payload.password);
      answer(captured.ok ? { ok: true, saved: captured.saved } : captured);
      if (captured.ok && captured.saved !== "known") {
        const site = controller.broker.captures[0]?.origin.replace(/^https?:\/\//, "") ?? "this site";
        out.notify(captured.saved === "update" ? "Update saved login?" : "Save login?", `Open Cloud Vault to save the login for ${site}.`);
        controller.changed();
      }
      return;
    }
    case "ui.state":
      controller.touch();
      answer(snapshot(text(payload.query)));
      return;
    case "ui.item": {
      controller.touch();
      const item = controller.item(text(payload.id));
      if (!item) {
        answer({ ok: false, reason: "That item isn't available." });
        return;
      }
      const login = item.kind === "login" ? (item.data as Login) : null;
      answer({
        ok: true,
        item: {
          id: item.id,
          kind: item.kind,
          title: item.data.title,
          urls: login?.urls ?? [],
          username: login?.username ?? "",
          hasTotp: Boolean(login?.totp),
          draft: draftOf(item),
        },
      });
      return;
    }
    case "ui.configure": {
      const server = text(payload.server) || controller.view().server;
      const idleMinutes = typeof payload.idleMinutes === "number" ? payload.idleMinutes : controller.view().idleMinutes;
      const saved = await controller.configure(server, idleMinutes);
      answer({ ...snapshot(), saved });
      return;
    }
    case "ui.signIn":
      await submitSignIn(controller, { server: text(payload.server) || controller.view().server, email: text(payload.email) }, text(payload.password), false);
      answer(snapshot());
      return;
    case "ui.signUp":
      await submitSignIn(controller, { server: text(payload.server) || controller.view().server, email: text(payload.email) }, text(payload.password), true);
      answer(snapshot());
      return;
    case "ui.resendVerification":
      await controller.resendVerification(text(payload.email) || controller.view().email);
      answer(snapshot());
      return;
    case "ui.unlock":
      await controller.unlock(text(payload.password));
      answer(snapshot());
      return;
    case "ui.reauthenticate":
      await controller.reauthenticate(text(payload.password));
      answer(snapshot());
      return;
    case "ui.lock":
      controller.lock();
      answer(snapshot());
      return;
    case "ui.signOut":
      await controller.signOut();
      answer(snapshot());
      return;
    case "ui.sync":
      await controller.sync();
      answer(snapshot());
      return;
    case "ui.fill": {
      const itemId = text(payload.itemId);
      if (itemId && out.offerFill) out.offerFill(itemId);
      answer(snapshot());
      return;
    }
    case "ui.copy": {
      const field = text(payload.field) as CopyField;
      if (!COPY_FIELDS.has(field)) {
        answer({ ok: false, reason: "Unknown field to copy." });
        return;
      }
      const copied = await controller.copy(text(payload.itemId), field);
      answer({ ...snapshot(), copied });
      return;
    }
    case "ui.save": {
      const id = text(payload.id) || undefined;
      const draft: Draft = {
        id,
        title: text(payload.title),
        url: text(payload.url),
        username: text(payload.username),
        password: text(payload.password),
        totp: text(payload.totp),
      };
      const existing = id ? controller.item(id) : null;
      const login = existing?.kind === "login" ? (existing.data as Login) : null;
      const saved = await controller.save("login", loginFromDraft(draft, login), id);
      answer({ ...snapshot(), savedId: saved?.id ?? null });
      return;
    }
    case "ui.remove":
      await controller.remove(text(payload.itemId));
      answer(snapshot());
      return;
    case "ui.generate": {
      controller.touch();
      const password = await controller.generate();
      answer({ ok: true, password });
      return;
    }
    case "ui.saveCapture":
      await controller.saveCapture(text(payload.origin), text(payload.username));
      answer(snapshot());
      return;
    case "ui.dismissCapture":
      controller.dismissCapture(text(payload.origin), text(payload.username));
      answer(snapshot());
      return;
    case "ui.devices": {
      const devices = await controller.devices();
      answer({ ...snapshot(), devices: devices ?? [] });
      return;
    }
    case "ui.revokeDevice": {
      await controller.revokeDevice(text(payload.id));
      const devices = await controller.devices();
      answer({ ...snapshot(), devices: devices ?? [] });
      return;
    }
    case "ui.openSettings":
      out.openSettings?.();
      answer({ ok: true });
      return;
    default:
      answer({ ok: false, reason: "Cloud Vault doesn't know that request" });
  }
}
