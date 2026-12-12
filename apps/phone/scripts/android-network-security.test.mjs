import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { JSDOM } from "jsdom";

function readXml(path) {
  const xml = readFileSync(new URL(path, import.meta.url), "utf8");
  return new JSDOM(xml, { contentType: "application/xml" }).window.document;
}

test("Android trusts system and user CAs and preserves HTTP browsing", () => {
  const android = "http://schemas.android.com/apk/res/android";
  const manifest = readXml("../android/app/src/main/AndroidManifest.xml");
  const app = manifest.querySelector("manifest > application");
  assert.equal(app.getAttributeNS(android, "networkSecurityConfig"), "@xml/network_security_config");

  const policy = readXml("../android/app/src/main/res/xml/network_security_config.xml");
  const base = policy.querySelector("network-security-config > base-config");
  const anchors = base.querySelectorAll(":scope > trust-anchors > certificates");
  assert.deepEqual(Array.from(anchors, (anchor) => anchor.getAttribute("src")).sort(), ["system", "user"]);

  const native = readXml("../../../packages/phone/android/src/main/AndroidManifest.xml");
  const http = native.querySelector("manifest > application").getAttributeNS(android, "usesCleartextTraffic");
  assert.equal(http, "true");
  assert.equal(base.getAttribute("cleartextTrafficPermitted"), http);
});
