import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { isAlive } from "../../lib/pid.mjs";
import { SOCKET, socketPathLimit } from "./gpui-driver.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const TYPICAL_LONG_HOME_BYTES = "/Users/".length + 20;
const MAC_SOCKET_LIMIT = socketPathLimit("darwin");
const macOnly = { skip: process.platform !== "darwin" && "quick-gate.sh unpacks with ditto and reads plists with PlistBuddy" };

const BENCH_STUB = `#!/bin/sh
[ -z "$QG_CALLS" ] || printf '%s\\n' "$*" >> "$QG_CALLS"
case "$1" in
  */gate-verdict.mjs) printf '%s' "$QG_VERDICT"; exit "\${QG_VERDICT_STATUS:-0}" ;;
  */bench-sweep.mjs) exit "\${QG_SWEEP_STATUS:-0}" ;;
esac
[ -e "$QG_ARGS" ] || printf '%s\\n' "$@" > "$QG_ARGS"
case "$*" in
  *"--only prepare"*) stage=prepare ;;
  *--prepared*) stage=round ;;
  *) stage="" ;;
esac
if [ -n "$QG_BENCH_PID" ] && [ "$stage" = "$QG_HANG_IN" ]; then
  exec "$QG_NODE" -e '
    const fs = require("node:fs");
    const file = process.env.QG_BENCH_PID;
    fs.writeFileSync(file + ".tmp", String(process.pid));
    fs.renameSync(file + ".tmp", file);
    const quitting = Number(process.env.QG_QUIT_MS || 0);
    if (quitting) for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => setTimeout(() => process.exit(1), quitting));
    setTimeout(() => process.exit(1), 60000);
  '
fi
exit "\${QG_BENCH_STATUS:-1}"
`;

function fakeApp(dir, version) {
  const contents = join(dir, "Ardia.app", "Contents");
  mkdirSync(contents, { recursive: true });
  writeFileSync(join(contents, "Info.plist"), `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>ArdiaMacApp</key><string>gpui</string><key>CFBundleShortVersionString</key><string>${version}</string></dict></plist>`);
  return join(dir, "Ardia.app");
}

function executable(file, text) {
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, text);
  chmodSync(file, 0o755);
}

function withGate({ version = "0.2.51-nightly.2", archive = null, args = () => [], env = {}, before = () => {} }, inspect) {
  const scratch = mkdtempSync("/tmp/qgh-");
  try {
    const home = join(scratch, "u".repeat(TYPICAL_LONG_HOME_BYTES - realpathSync(scratch).length - 1));
    mkdirSync(home);
    const repo = join(scratch, "repo");
    const script = join(repo, "scripts/benchmarks/desktop/quick-gate.sh");
    mkdirSync(dirname(script), { recursive: true });
    copyFileSync(join(here, "quick-gate.sh"), script);
    executable(join(repo, "scripts/agent/unregister-builds"), "#!/bin/sh\nexit 0\n");
    execFileSync("git", ["init", "-q", repo]);
    const bin = join(scratch, "bin");
    executable(join(bin, "node"), BENCH_STUB);
    const app = fakeApp(join(scratch, "candidate"), version);
    let candidate = app;
    if (archive?.endsWith(".zip")) {
      candidate = join(scratch, archive);
      execFileSync("ditto", ["-c", "-k", "--keepParent", app, candidate]);
    } else if (archive) {
      candidate = join(scratch, archive);
      writeFileSync(candidate, "not a disk image");
    }
    const control = fakeApp(join(scratch, "control"), "0.2.50-nightly.1");
    const benchArgs = join(scratch, "bench-args");
    const ctx = { scratch, home };
    before(ctx);
    const run = spawnSync("bash", [script, candidate, "--control", control, ...args(ctx)], {
      encoding: "utf8",
      timeout: 60_000,
      env: { PATH: `${bin}:${process.env.PATH}`, HOME: home, QUICK_GATE_LOCKED: "1", QG_ARGS: benchArgs, ...env },
    });
    const prepArgs = existsSync(benchArgs) ? readFileSync(benchArgs, "utf8").split("\n") : null;
    const prep = prepArgs && prepArgs[prepArgs.indexOf("--out") + 1];
    const scratchOuts = existsSync(join(home, "ardia-scratch")) ? readdirSync(join(home, "ardia-scratch")) : [];
    return inspect({ ...ctx, run, prep, scratchOuts, log: `${run.stdout}${run.stderr}` });
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

function assertSocketsFit(out, label) {
  const dirs = ["prep/candidate/template", "prep/control/template", "round2/candidate/data/launch-9", "round2/candidate/data/quick-9"];
  for (const socket of dirs.map((d) => join(out, d, SOCKET))) {
    assert.ok(Buffer.byteLength(socket) <= MAC_SOCKET_LIMIT, `${label}: ${socket} is ${Buffer.byteLength(socket)} bytes`);
  }
}

test("the default --out keeps every control socket the quick gate binds inside the Unix socket path limit on a typical macOS home", macOnly, () => {
  for (const version of ["0.2.51-nightly.2", "0.2.51-nightly.12", "0.2.51"]) {
    withGate({ version }, ({ run, prep, log }) => {
      assert.equal(run.status, 12, `${version}: ${log}`);
      assert.ok(prep, `${version}: the prepare never started: ${log}`);
      assert.match(prep, /\/ardia-scratch\/[^/]+\/prep$/, version);
      assertSocketsFit(dirname(prep), version);
    });
  }
});

test("a release .zip or .dmg names the default --out from its file name, without the Ardia- prefix, and still fits the socket limit", macOnly, () => {
  for (const [archive, name] of [["Ardia-0.2.51-nightly.2.zip", "qg-0.2.51n2"], ["ardia-0.2.51-nightly.12.zip", "qg-0.2.51n12"]]) {
    withGate({ archive }, ({ run, prep, log }) => {
      assert.equal(run.status, 12, `${archive}: ${log}`);
      assert.ok(prep, `${archive}: the prepare never started: ${log}`);
      assert.equal(prep.split("/").at(-2), name, archive);
      assertSocketsFit(dirname(prep), archive);
    });
  }
  withGate({ archive: "Ardia-0.2.51-nightly.2.dmg" }, ({ run, scratchOuts, log }) => {
    assert.equal(run.status, 10, log);
    assert.match(run.stderr, /couldn't mount/);
    assert.deepEqual(scratchOuts, ["qg-0.2.51n2"]);
  });
});

test("an --out too deep for the control socket is refused before anything is prepared", macOnly, () => {
  withGate({ args: ({ scratch }) => ["--out", join(scratch, "x".repeat(MAC_SOCKET_LIMIT - 40))] }, ({ run, prep, log }) => {
    assert.equal(run.status, 64, log);
    assert.match(run.stderr, /too deep: .*ArdiaControl\.sock would pass macOS's 103-byte Unix socket path limit/);
    assert.equal(prep, null);
  });
});

const verdictOut = ({ scratch }) => join(scratch, "o");
const staleVerdict = (contents) => (ctx) => {
  mkdirSync(verdictOut(ctx));
  writeFileSync(join(verdictOut(ctx), "verdict.md"), contents);
  chmodSync(join(verdictOut(ctx), "verdict.md"), 0o444);
};

test("an empty verdict fails the gate even when an old verdict.md says it passed and can't be overwritten", macOnly, () => {
  withGate({ env: { QG_BENCH_STATUS: "0", QG_VERDICT: "" }, args: (ctx) => ["--out", verdictOut(ctx)], before: staleVerdict("gate: pass (2 rounds)\n") }, ({ run, log }) => {
    assert.equal(run.status, 15, log);
    assert.match(run.stderr, /printed no verdict/);
  });
});

test("a printed verdict replaces the old verdict.md and keeps gate-verdict's exit status", macOnly, () => {
  const verdict = "| row | control | candidate |\ngate: FAIL (tab switch)";
  withGate({ env: { QG_BENCH_STATUS: "0", QG_VERDICT: verdict, QG_VERDICT_STATUS: "1" }, args: (ctx) => ["--out", verdictOut(ctx)], before: staleVerdict("gate: pass (2 rounds)\n") }, (ctx) => {
    assert.equal(ctx.run.status, 1, ctx.log);
    assert.match(ctx.run.stdout, /gate: FAIL \(tab switch\)/);
    assert.equal(readFileSync(join(verdictOut(ctx), "verdict.md"), "utf8"), `${verdict}\n`);
  });
});

test("a verdict that can't be saved fails the gate", macOnly, () => {
  const before = (ctx) => mkdirSync(join(verdictOut(ctx), "verdict.md", "in-the-way"), { recursive: true });
  withGate({ env: { QG_BENCH_STATUS: "0", QG_VERDICT: "gate: pass (2 rounds)" }, args: (ctx) => ["--out", verdictOut(ctx)], before }, ({ run, log }) => {
    assert.equal(run.status, 15, log);
    assert.match(run.stderr, /couldn't save the verdict/);
  });
});

function cancellableGate(scratch, { underLock = false, env = {} } = {}) {
  const repo = join(scratch, "repo");
  const script = join(repo, "scripts/benchmarks/desktop/quick-gate.sh");
  mkdirSync(dirname(script), { recursive: true });
  copyFileSync(join(here, "quick-gate.sh"), script);
  executable(join(repo, "scripts/agent/unregister-builds"), "#!/bin/sh\nexit 0\n");
  if (underLock) executable(join(repo, "scripts/agent/locked"), readFileSync(join(here, "../../agent/locked"), "utf8"));
  execFileSync("git", ["init", "-q", repo]);
  executable(join(scratch, "bin", "node"), BENCH_STUB);
  const candidate = fakeApp(join(scratch, "candidate"), "0.2.52-nightly.2");
  const control = fakeApp(join(scratch, "control"), "0.2.52-nightly.1");
  return spawn("bash", [script, candidate, "--control", control, "--out", join(scratch, "o")], {
    detached: underLock,
    env: {
      PATH: `${join(scratch, "bin")}:${process.env.PATH}`,
      HOME: scratch,
      ...(underLock ? {} : { QUICK_GATE_LOCKED: "1" }),
      QG_ARGS: join(scratch, "bench-args"),
      QG_BENCH_STATUS: "0",
      QG_CALLS: join(scratch, "calls"),
      QG_BENCH_PID: join(scratch, "bench.pid"),
      QG_NODE: process.execPath,
      ...env,
    },
  });
}

async function benchStarted(scratch, gate, label) {
  let stderr = "";
  gate.stderr.on("data", (d) => (stderr += d));
  const exited = new Promise((resolve) => gate.once("close", (status) => resolve(status)));
  const benchPid = join(scratch, "bench.pid");
  for (let i = 0; i < 200 && !existsSync(benchPid); i++) await new Promise((r) => setTimeout(r, 100));
  assert.ok(existsSync(benchPid), `${label}: the bench never started: ${stderr}`);
  const bench = Number(readFileSync(benchPid, "utf8").trim());
  assert.ok(isAlive(bench), `${label}: the bench isn't running`);
  return { bench, exited, stderr: () => stderr };
}

async function cancelGate({ signal, hangIn = "round", sweepStatus = "0" }) {
  const scratch = mkdtempSync("/tmp/qgs-");
  try {
    const gate = cancellableGate(scratch, { env: { QG_HANG_IN: hangIn, QG_SWEEP_STATUS: sweepStatus } });
    const { bench, exited, stderr: output } = await benchStarted(scratch, gate, `${signal} in ${hangIn}`);
    gate.kill(signal);
    const status = await exited;
    const stderr = output();
    const benchOutlivedGate = isAlive(bench);
    if (benchOutlivedGate) process.kill(bench, "SIGKILL");
    assert.ok(!benchOutlivedGate, `${signal} in ${hangIn}: the bench (pid ${bench}) still runs after the gate exited`);
    const recorded = readFileSync(join(scratch, "calls"), "utf8").trim().split("\n");
    return { status, stderr, recorded, sweep: `bench-sweep.mjs stop --under ${join(realpathSync(scratch), "o")}` };
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

test("INT, TERM or HUP from the lock stops the running round's whole group, sweeps its app instances and only then exits", macOnly, async () => {
  for (const [signal, code] of [["SIGTERM", 143], ["SIGINT", 130], ["SIGHUP", 129]]) {
    const { status, stderr, recorded, sweep } = await cancelGate({ signal });
    assert.equal(status, code, `${signal}: ${stderr}`);
    assert.match(stderr, new RegExp(`stopped by ${signal}; the bench and its app instances are gone`));
    assert.ok(recorded.at(-1).endsWith(sweep), recorded.join("\n"));
    assert.ok(!recorded.some((line) => /gate-verdict/.test(line)), recorded.join("\n"));
  }
});

test("a signal during the prepare stops the prepare's group and sweeps before any round starts", macOnly, async () => {
  const { status, stderr, recorded, sweep } = await cancelGate({ signal: "SIGTERM", hangIn: "prepare" });
  assert.equal(status, 143, stderr);
  assert.ok(recorded.at(-1).endsWith(sweep), recorded.join("\n"));
  assert.ok(!recorded.some((line) => /--prepared|gate-verdict/.test(line)), recorded.join("\n"));
});

test("a sweep that fails after a signal is reported and the gate still exits with the signal's code", macOnly, async () => {
  const { status, stderr, recorded, sweep } = await cancelGate({ signal: "SIGTERM", sweepStatus: "1" });
  assert.equal(status, 143, stderr);
  assert.match(stderr, /stopped by SIGTERM; couldn't confirm all app instances under .* exited/);
  assert.doesNotMatch(stderr, /are gone/);
  assert.ok(recorded.at(-1).endsWith(sweep), recorded.join("\n"));
});

test("a ^C or tool timeout that signals the whole locked command keeps perflab held until the quitting bench is gone", macOnly, async () => {
  const scratch = mkdtempSync("/tmp/qgl-");
  const lockRoot = mkdtempSync("/tmp/qglk-");
  const lockEnv = { AC_LOCK_ROOT: lockRoot, AC_LOCKED_SLICE: "1" };
  const locked = join(scratch, "repo/scripts/agent/locked");
  const lockFree = () => spawnSync(locked, ["perflab", "--wait", "0", "--", "true"], { env: { ...process.env, ...lockEnv, AC_LOCKED_QUIET_BUSY: "1" } }).status === 0;
  let bench = 0;
  let gate = null;
  try {
    gate = cancellableGate(scratch, { underLock: true, env: { ...lockEnv, QG_HANG_IN: "round", QG_QUIT_MS: "1500" } });
    const started = await benchStarted(scratch, gate, "SIGTERM under the lock");
    bench = started.bench;
    assert.ok(!lockFree(), "the gate runs without holding perflab");
    process.kill(-gate.pid, "SIGTERM");
    let heldWhileBenchQuit = false;
    let freed = false;
    let freedWhileBenchRan = false;
    for (let i = 0; i < 200 && !freed; i++) {
      freed = lockFree();
      const benchRunning = isAlive(bench);
      if (freed) freedWhileBenchRan = benchRunning;
      else heldWhileBenchQuit ||= benchRunning;
      if (!freed) await new Promise((r) => setTimeout(r, 50));
    }
    assert.ok(freed, `perflab was never given back: ${started.stderr()}`);
    assert.ok(!freedWhileBenchRan, `perflab was free while the bench (pid ${bench}) was still quitting: ${started.stderr()}`);
    assert.ok(heldWhileBenchQuit, "the bench was gone before the lock was first checked, so this proves nothing");
    const status = await started.exited;
    assert.ok(status === 143 || gate.signalCode === "SIGTERM", `the locked gate ended with ${status ?? gate.signalCode}: ${started.stderr()}`);
    assert.ok(!isAlive(bench), `the bench (pid ${bench}) outlived the gate`);
  } finally {
    try {
      if (gate) process.kill(-gate.pid, "SIGKILL");
    } catch {}
    if (bench && isAlive(bench)) process.kill(bench, "SIGKILL");
    rmSync(scratch, { recursive: true, force: true });
    rmSync(lockRoot, { recursive: true, force: true });
  }
});
