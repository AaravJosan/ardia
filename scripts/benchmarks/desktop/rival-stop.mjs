import { spawn } from "node:child_process";
import { once } from "node:events";
import { constants } from "node:os";
import { groupAlive, isAlive } from "../../lib/pid.mjs";
import { processRows } from "./processes.mjs";

let pending;

export async function untilExit(file, args) {
  try {
    pending = spawn(file, args, { detached: true, stdio: "ignore" });
    const [code] = await once(pending, "exit");
    return code ?? 1;
  } catch {
    return 1;
  } finally {
    pending = null;
  }
}

export function stopApps(apps, { termMs = 15_000, killMs = 5_000, pollMs = 200 } = {}) {
  const live = [...apps];
  if (!live.length) return [];
  const known = new Map(live.filter((app) => app.pid).map((app) => [app.pid, undefined]));
  const gone = new Set();
  const pids = () => {
    let rows = null;
    try {
      rows = processRows();
    } catch {}
    for (const [pid, started] of known) {
      const row = rows?.find((r) => r.pid === pid);
      if (rows ? !row || (started != null && row.started !== started) : !isAlive(pid)) known.delete(pid), gone.add(pid);
      else if (row) known.set(pid, row.started);
    }
    const unclaimed = rows?.filter((r) => !gone.has(r.pid));
    if (unclaimed) for (const app of live) try {
      for (const { pid, started } of app.ownPids(unclaimed)) if (!known.has(pid)) known.set(pid, started);
    } catch {}
    return [...known.keys()];
  };
  return stopPids(pids, termMs, killMs, pollMs);
}

function stopPids(pids, termMs, killMs, pollMs) {
  const sleeper = new Int32Array(new SharedArrayBuffer(4));
  let remaining = pids();
  for (const [signal, ms] of [["SIGTERM", termMs], ["SIGKILL", killMs]]) {
    const signalled = new Set();
    const deadline = performance.now() + ms;
    for (;;) {
      for (const pid of remaining) if (!signalled.has(pid)) {
        signalled.add(pid);
        try {
          process.kill(pid, signal);
        } catch {}
      }
      if (!remaining.length || performance.now() >= deadline) break;
      Atomics.wait(sleeper, 0, 0, Math.min(pollMs, deadline - performance.now()));
      remaining = pids();
    }
  }
  return remaining;
}

export function onCancel(stop) {
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"])
    process.on(signal, () => {
      try {
        const pid = pending?.pid;
        if (pid) stopPids(() => groupAlive(pid) ? [-pid] : [], 5000, 1000, 50);
        stop(signal);
      } finally {
        process.exit(128 + constants.signals[signal]);
      }
    });
}
