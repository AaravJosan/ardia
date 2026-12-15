import { fetch } from "ardia/net";
import { get as secretGet, set as secretSet, remove as secretRemove } from "ardia/secrets";
import { get as storageGet, set as storageSet } from "ardia/storage";
import { readText, writeText } from "ardia/clipboard";
import { active, activeChanged, open as openTab } from "ardia/tabs";
import { message, disconnected, reply, broadcast } from "ardia/extensions";
import { notify } from "ardia/chrome";
import { rpcBackend } from "./backend.ts";
import { handleMessage, panelSnapshot } from "./bridge.ts";
import type { BridgeMessage } from "./bridge.ts";
import { Controller } from "./controller.ts";
import type { HttpRequest, HttpResponse } from "./api.ts";
import { CryptoQueue } from "./rpc.ts";

export const SETTINGS_URL = "ardia://plugin/cloud-vault/settings";

const queue = new CryptoQueue((client, requestId, payload) => reply(client, requestId, payload));

export const controller = new Controller({
  http: (url: string, init: HttpRequest) => fetch(url, init) as Promise<HttpResponse>,
  backend: rpcBackend((op, args) => queue.call(op, args)),
  secrets: { get: secretGet, set: secretSet, remove: secretRemove },
  storage: { get: storageGet, set: storageSet },
  clipboard: { readText, writeText },
  activeUrl: () => active()?.url ?? null,
  now: () => Date.now(),
});

export function companionReady(): boolean {
  return queue.ready;
}

export function offerFill(itemId: string): void {
  broadcast("autofill.offer", { itemId });
}

export function openSettingsPage(): void {
  Promise.resolve(openTab(SETTINGS_URL)).catch(() => {});
}

function broadcastState(): void {
  try {
    broadcast("panel.state", panelSnapshot(controller, queue, active()?.url ?? null));
  } catch {}
}

let wired = false;

export function startRuntime(): void {
  if (wired) return;
  wired = true;
  controller.subscribe(() => broadcastState());
  activeChanged.on(() => broadcastState());
  message.on((event: BridgeMessage) => {
    handleMessage(event, controller, queue, {
      reply: (client, requestId, payload) => {
        try {
          reply(client, requestId, payload);
        } catch {}
      },
      notify: (title, body) => {
        notify(title, body).catch(() => {});
      },
      offerFill,
      openSettings: openSettingsPage,
      activeUrl: () => active()?.url ?? null,
    }).catch(() => {});
  });
  disconnected.on((event: { client: number }) => {
    queue.disconnected(event.client);
    broadcastState();
  });
  controller.start().catch(() => {});
}
