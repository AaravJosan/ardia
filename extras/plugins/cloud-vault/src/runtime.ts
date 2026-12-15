import { fetch } from "ardia/net";
import { get as secretGet, set as secretSet, remove as secretRemove } from "ardia/secrets";
import { get as storageGet, set as storageSet } from "ardia/storage";
import { readText, writeText } from "ardia/clipboard";
import { active, activeChanged, open as openTab } from "ardia/tabs";
import { message, disconnected, reply, broadcast } from "ardia/extensions";
import { notify } from "ardia/chrome";
import { current as currentTheme, changed as themeChanged } from "ardia/theme";
import {
  spawn as procSpawn,
  write as procWrite,
  closeStdin as procCloseStdin,
  kill as procKill,
  output as procOutput,
  exit as procExit,
} from "ardia/process";
import {
  exists as fsExists,
  readText as fsReadText,
  remove as fsRemove,
  watch as fsWatch,
  unwatch as fsUnwatch,
  changed as fsChanged,
  paths as fsPaths,
} from "ardia/fs";
import { rpcBackend } from "./backend.ts";
import { handleMessage, panelSnapshot } from "./bridge.ts";
import type { BridgeMessage, ThemeSnapshot } from "./bridge.ts";
import { Controller } from "./controller.ts";
import type { HttpRequest, HttpResponse } from "./api.ts";
import { IntegrationManager } from "./providers/index.ts";
import type { ExecFn, ExecOptions, ExecResult, FsLike } from "./providers/index.ts";
import { CryptoQueue } from "./rpc.ts";

const DEFAULT_EXEC_TIMEOUT_MS = 90_000;
const DEFAULT_MAX_STDOUT_BYTES = 32 * 1024 * 1024;
const MAX_STDERR_BYTES = 1024 * 1024;

type RunningProc = {
  stdout: string;
  stderr: string;
  stdoutBytes: number;
  stderrBytes: number;
  maxBytes: number;
  timer: ReturnType<typeof setTimeout> | null;
  done: (result: ExecResult) => void;
};

const runningProcs = new Map<number, RunningProc>();
const watchHandlers = new Map<number, () => void>();
let processEventsWired = false;
let fsEventsWired = false;

function ensureProcessEvents(): void {
  if (processEventsWired) return;
  processEventsWired = true;
  procOutput.on((event: { id: number; stream: "stdout" | "stderr"; data: string }) => {
    const entry = runningProcs.get(event.id);
    if (!entry) return;
    if (event.stream === "stdout") {
      if (entry.stdoutBytes < entry.maxBytes) {
        const room = entry.maxBytes - entry.stdoutBytes;
        const slice = event.data.length > room ? event.data.slice(0, room) : event.data;
        entry.stdout += slice;
        entry.stdoutBytes += slice.length;
      }
    } else if (entry.stderrBytes < MAX_STDERR_BYTES) {
      const room = MAX_STDERR_BYTES - entry.stderrBytes;
      const slice = event.data.length > room ? event.data.slice(0, room) : event.data;
      entry.stderr += slice;
      entry.stderrBytes += slice.length;
    }
  });
  procExit.on((event: { id: number; code: number | null; signal: number | null }) => {
    const entry = runningProcs.get(event.id);
    if (!entry) return;
    runningProcs.delete(event.id);
    if (entry.timer !== null) clearTimeout(entry.timer);
    entry.done({
      code: typeof event.code === "number" ? event.code : 1,
      stdout: entry.stdout,
      stderr: entry.stderr,
    });
  });
}

function ensureFsEvents(): void {
  if (fsEventsWired) return;
  fsEventsWired = true;
  fsChanged.on((event: { id: number; path: string; kind: string }) => {
    const handler = watchHandlers.get(event.id);
    if (handler && event.kind !== "removed") handler();
  });
}

const hostExec: ExecFn = async (binary: string, args: string[], options?: ExecOptions): Promise<ExecResult> => {
  ensureProcessEvents();
  const timeoutMs = options?.timeoutMs ?? DEFAULT_EXEC_TIMEOUT_MS;
  const maxBytes = options?.maxBytes ?? DEFAULT_MAX_STDOUT_BYTES;
  const spawned = await procSpawn(binary, args, { env: options?.env });
  const id = spawned.id;
  return new Promise<ExecResult>((resolve) => {
    let settled = false;
    const finish = (result: ExecResult) => {
      if (settled) return;
      settled = true;
      resolve(result);
    };
    const entry: RunningProc = {
      stdout: "",
      stderr: "",
      stdoutBytes: 0,
      stderrBytes: 0,
      maxBytes,
      timer: null,
      done: finish,
    };
    runningProcs.set(id, entry);
    if (timeoutMs > 0) {
      entry.timer = setTimeout(() => {
        if (!runningProcs.has(id)) return;
        runningProcs.delete(id);
        procKill(id, "kill").catch(() => {});
        finish({ code: 124, stdout: entry.stdout, stderr: entry.stderr || "timed out" });
      }, timeoutMs);
    }
    if (typeof options?.stdin === "string" && options.stdin.length > 0) {
      procWrite(id, options.stdin)
        .then(() => {
          try {
            procCloseStdin(id);
          } catch {}
        })
        .catch(() => {});
    } else {
      try {
        procCloseStdin(id);
      } catch {}
    }
  });
};

const hostFs: FsLike = {
  exists: (path: string) => fsExists(path).catch(() => false),
  readText: (path: string) => fsReadText(path),
  remove: (path: string) => fsRemove(path, { recursive: false }),
  watch: async (path: string, onChange: () => void) => {
    ensureFsEvents();
    const id = await fsWatch(path);
    watchHandlers.set(id, onChange);
    return () => {
      watchHandlers.delete(id);
      try {
        fsUnwatch(id);
      } catch {}
    };
  },
};

function readHomeDir(): string | undefined {
  try {
    const info = fsPaths();
    return typeof info?.homeDir === "string" && info.homeDir ? info.homeDir : undefined;
  } catch {
    return undefined;
  }
}

export function themeSnapshot(): ThemeSnapshot {
  try {
    return currentTheme();
  } catch {
    return { dark: true, tokens: {}, revision: 0 };
  }
}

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

export const integrations = new IntegrationManager({
  controller,
  exec: hostExec,
  fs: hostFs,
  secrets: { get: secretGet, set: secretSet, remove: secretRemove },
  storage: { get: storageGet, set: storageSet },
  now: () => Date.now(),
  openUrl: (url: string) => {
    Promise.resolve(openTab(url)).catch(() => {});
  },
  homeDir: readHomeDir(),
});

export function companionReady(): boolean {
  return queue.ready;
}

export function offerFill(itemId: string): void {
  broadcast("autofill.offer", { itemId });
}

function broadcastState(): void {
  try {
    broadcast("panel.state", panelSnapshot(controller, queue, active()?.url ?? null, "", themeSnapshot(), integrations.statuses()));
  } catch {}
}

let wired = false;

export function startRuntime(): void {
  if (wired) return;
  wired = true;
  controller.subscribe(() => broadcastState());
  integrations.subscribe(() => broadcastState());
  activeChanged.on(() => broadcastState());
  themeChanged.on(() => broadcastState());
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
      activeUrl: () => active()?.url ?? null,
      theme: themeSnapshot,
      providers: integrations,
    }).catch(() => {});
  });
  disconnected.on((event: { client: number }) => {
    queue.disconnected(event.client);
    broadcastState();
  });
  controller
    .start()
    .then(() => integrations.start())
    .catch(() => {});
}
