import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const V8_HIGH_PRIORITY_THREADS = [
  "V8ConcurrentSparkplug",
  "V8ConcurrentSparkplugHighPriorityThreads",
  "V8ConcurrentMaglevHighPriorityThreads",
  "V8ConcurrentMarkingHighPriorityThreads",
];
const OPTIMIZED_PAGE_SCRIPTS = ["crates/ardia-engine/src/page_script.js", "packages/ardiacore/ios/page_script.js"];

function cppString(source, name) {
  const start = source.indexOf(name);
  assert.ok(start >= 0, `${name} is declared`);
  const end = source.indexOf(";", start);
  return [...source.slice(start, end).matchAll(/"([^"]*)"/g)].map((match) => match[1]).join("");
}

function body(source, signature) {
  const start = source.indexOf(signature);
  assert.ok(start >= 0, `${signature} exists`);
  return source.slice(start, source.indexOf("\n}\n", start));
}

function features(list) {
  return list.split(",").map((entry) => entry.trim()).filter(Boolean);
}

test("desktop releases keep official PGO and never override ThinLTO off", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "desktop-gn-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const env = { PATH: process.env.PATH, AC_CHROMIUM_BUILD: dir };
  const values = (args, key) => args.filter((arg) => arg.startsWith(`${key}=`));
  for (const os of ["mac", "linux", "win"]) {
    const config = fileURLToPath(new URL(os === "win" ? "../" : "../../../../engine/patches/build/", import.meta.url));
    for (const cpu of ["x64", "arm64"]) {
      const target = `${os}-${cpu}`;
      const r = spawnSync("bash", ["-c", 'source "$1/env.sh" && source "$1/gn_defines.sh" && printf "%s\\n" "${_gn_args[@]}"', "bash", config], {
        encoding: "utf8",
        env: { ...env, AC_TARGET_OS: os, AC_TARGET_CPU: cpu, WIN_CPU: cpu },
      });
      assert.equal(r.status, 0, `${target}: ${r.stderr}`);
      const args = r.stdout.trim().split("\n");
      for (const flag of [`target_os="${os}"`, `target_cpu="${cpu}"`, "is_official_build=true", "is_debug=false", "is_component_build=false", "chrome_pgo_phase=2"]) {
        assert.deepEqual(values(args, flag.split("=")[0]), [flag], `${target} needs ${flag}`);
      }
      for (const option of ["is_clang", "use_lld", "use_thin_lto", "thin_lto_enable_optimizations"]) {
        const entries = values(args, option);
        if (entries.length) assert.deepEqual(entries, [`${option}=true`], `${target} overrides ${option}`);
      }
    }
  }
});

test("macOS, Linux and Windows each enable all four V8 high-priority concurrent thread features", () => {
  const mac = read("../../../../crates/ardia-engine/src/launch.rs");
  const macList = mac.match(/const ENABLED_FEATURES: &str = "([^"]*)"/s)[1].replace(/\\\n/g, "");
  const linux = read("../../../../engine/ardiacore-linux/src/ardia/core/ac_launch_switches_linux.cc");
  const windows = read("../src/ardia/win/launch_features.h");
  const lists = {
    macOS: features(macList),
    Linux: features(cppString(linux, "kV8HighPriorityFeatures[]")),
    Windows: features(cppString(windows, "kV8HighPriorityThreads")),
  };
  for (const [platform, list] of Object.entries(lists)) {
    for (const feature of V8_HIGH_PRIORITY_THREADS) {
      assert.ok(list.includes(feature), `${platform} enables ${feature}`);
    }
  }
  assert.match(linux, /MergeLinuxFeatures\(command, kEnableFeaturesSwitch, kV8HighPriorityFeatures\)/);
});

test("every Windows browser launch path merges the V8 high-priority thread features into --enable-features", () => {
  const main = read("../src/ardia/win/main.cc");
  const merge = /AddFeatures\(command_line, switches::kEnableFeatures,\s*ardia_win::launch_features::kV8HighPriorityThreads\)/;
  assert.match(body(main, "void AddLaunchSwitches("), merge, "the GPUI host launch enables them");
  assert.match(body(main, "void BeforeWebUIChromeMain("), merge, "the WebUI shell launch enables them");
  assert.match(body(main, "void AddFeatures("), /launch_features::Merged\(/, "feature switches merge instead of appending repeats");
});

test("macOS, Linux and Windows each disable MemoryMeasurementInFreezingPolicy by default while honoring explicit enables", () => {
  const feature = "MemoryMeasurementInFreezingPolicy";
  const mac = read("../../../../crates/ardia-engine/src/launch.rs");
  const macList = mac.match(/const DISABLED_FEATURES: &str = "([^"]*)"/s)[1].replace(/\\\n/g, "");
  const linux = read("../../../../engine/ardiacore-linux/src/ardia/core/ac_launch_switches_linux.cc");
  const windows = read("../src/ardia/win/launch_features.h");
  const main = read("../src/ardia/win/main.cc");
  assert.ok(features(macList).includes(feature), `macOS disables ${feature}`);
  assert.equal(cppString(linux, "kFrozenTabMemoryPollFeature[]"), feature, `Linux declares ${feature}`);
  assert.match(
    linux,
    /MergeLinuxFeaturesUnlessListed\(command, kDisableFeaturesSwitch,\s*kFrozenTabMemoryPollFeature,\s*kEnableFeaturesSwitch\)/,
    "Linux skips disabling it when explicitly enabled",
  );
  assert.equal(cppString(windows, "kFrozenTabMemoryPoll"), feature, `Windows declares ${feature}`);
  const disable = /AddDefaultDisabledFeatures\(command_line,\s*ardia_win::launch_features::kFrozenTabMemoryPoll\)/;
  assert.match(body(main, "void AddLaunchSwitches("), disable, "the GPUI host launch disables it");
  assert.match(body(main, "void BeforeWebUIChromeMain("), disable, "the WebUI shell launch disables it");
  assert.match(
    body(main, "void AddDefaultDisabledFeatures("),
    /launch_features::Merged\([^;]*switches::kEnableFeatures/s,
    "Windows skips disabling it when explicitly enabled",
  );
});

test("a page script Windows compiles is one of the optimized shared copies, never a stale fork", () => {
  const root = new URL("../src/ardia/win/", import.meta.url);
  const files = readdirSync(root, { recursive: true }).filter((name) => name.endsWith("BUILD.gn"));
  const named = files.flatMap((name) => [...read(`../src/ardia/win/${name}`).matchAll(/"([^"]*page_script\.js)"/g)].map((match) => match[1]));
  for (const script of named) {
    assert.ok(OPTIMIZED_PAGE_SCRIPTS.some((path) => script.endsWith(path)), `${script} is a shared optimized page script`);
  }
  const copies = read("../../../../engine/ardiacore-linux/copies.tsv");
  assert.match(copies, /^packages\/ardiacore\/ios\/page_script\.js\tardia\/core\/page_script\.js$/m);
});
