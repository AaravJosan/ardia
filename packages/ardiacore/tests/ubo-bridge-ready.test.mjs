import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";

const scripts = readFileSync(new URL("../../../crates/ardia-app/src/content_blocker/scripts.rs", import.meta.url), "utf8");
const ORIGIN = "chrome-extension://blockjmkbacgjkknlgpkjjiijinjdanf";
const PRELUDE = /const PRELUDE: &str = r#"([\s\S]*?)"#;/.exec(scripts)?.[1];

function bridge(background, leftMs) {
  const answered = new Promise((resolve) => {
    const messaging = {
      send: (channel, message) => Promise.resolve(message.what === "getWhitelist" ? { whitelist: ["example.com"] } : {}),
    };
    const chrome = {
      extension: { getBackgroundPage: () => background.page },
      runtime: { lastError: undefined },
      storage: { local: { get: (key, done) => done({}), set: (value, done) => done(), remove: (key, done) => done() } },
    };
    const post = (kind, payload) => resolve(JSON.parse(payload));
    const context = vm.createContext({
      chrome,
      post,
      location: { origin: ORIGIN, href: `${ORIGIN}/blank.html` },
      self: { vAPI: { messaging } },
      vAPI: { messaging },
      setTimeout,
      clearTimeout,
      Promise,
      Error,
      Date,
      Math,
      JSON,
      String,
    });
    const code = PRELUDE.replace("%FAILING%", "false")
      .replace("%OFF%", '"/^(?:ardia-blocking-off|)/"')
      .replace("%ORIGIN%", JSON.stringify(ORIGIN))
      .replace("%LEFT%", String(leftMs))
      .replace("%RELOAD%", "4000")
      .replace("%EXPRESSION%", "trusted().then((t) => t.whitelist)");
    vm.runInContext(code, context);
  });
  return answered;
}

test("the bridge answers once uBlock Origin filters, even while its start sequence never finishes", async () => {
  assert.ok(PRELUDE, "scripts.rs has PRELUDE");
  const stalledAfterFiltering = { page: { "µBlock": { readyToFilter: true, isReadyPromise: new Promise(() => {}) } } };
  const started = Date.now();
  assert.deepEqual(await bridge(stalledAfterFiltering, 5000), { value: ["example.com"] });
  assert.ok(Date.now() - started < 1000);
});

test("the bridge answers when uBlock Origin starts filtering partway through the wait", async () => {
  const ublock = { readyToFilter: false, isReadyPromise: new Promise(() => {}) };
  setTimeout(() => {
    ublock.readyToFilter = true;
  }, 60);
  assert.deepEqual(await bridge({ page: { "µBlock": ublock } }, 5000), { value: ["example.com"] });
});

test("the bridge follows a uBlock Origin that restarted into a new background page", async () => {
  const background = { page: { "µBlock": { readyToFilter: false, isReadyPromise: new Promise(() => {}) } } };
  setTimeout(() => {
    background.page = { "µBlock": { readyToFilter: false, isReadyPromise: Promise.resolve() } };
  }, 60);
  assert.deepEqual(await bridge(background, 5000), { value: ["example.com"] });
});

test("a uBlock Origin that never starts filtering still times out instead of hanging", async () => {
  const neverReady = { page: { "µBlock": { readyToFilter: false, isReadyPromise: new Promise(() => {}) } } };
  assert.deepEqual(await bridge(neverReady, 80), { error: "uBlock Origin: timed out" });
  assert.deepEqual(await bridge({ page: null }, 80), { error: "uBlock Origin: timed out" });
});

test("a uBlock Origin whose start failed before it could filter reports the failure", async () => {
  const failed = Promise.reject(new Error("start failed"));
  failed.catch(() => {});
  const broken = { page: { "µBlock": { readyToFilter: false, isReadyPromise: failed } } };
  assert.deepEqual(await bridge(broken, 5000), { error: "start failed" });
});
