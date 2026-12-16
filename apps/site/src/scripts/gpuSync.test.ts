import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const source = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");

function body(text: string, marker: string) {
  const start = text.indexOf(marker);
  assert.notEqual(start, -1, `missing ${marker}`);
  const open = text.indexOf("{", text.indexOf(")", start));
  let depth = 0;
  for (let i = open; i < text.length; i++) {
    if (text[i] === "{") depth++;
    else if (text[i] === "}" && --depth === 0) return text.slice(open, i + 1);
  }
  throw new Error(`unbalanced ${marker}`);
}

const READBACKS = /getImageData|readPixels|updateToneFromSource|checkFramebufferStatus|getError\(/;

test("hero glass redraws from the live meadow without reading pixels back to the CPU", () => {
  const glass = source("./liquidGlass.ts");
  assert.doesNotMatch(body(glass, "  drawFromMeadowDirect("), READBACKS);
  assert.doesNotMatch(body(glass, "  uploadMeadowDirect("), READBACKS);
});

test("the meadow only checks framebuffer completeness after its last frame's fence has signalled", () => {
  const scene = source("./meadow/scene.ts");
  const count = (text: string, needle: string) => text.split(needle).length - 1;
  assert.equal(count(scene, "checkFramebufferStatus"), 1);
  assert.match(body(scene, "  const framebufferComplete = ("), /checkFramebufferStatus/);
  assert.equal(count(scene, "framebufferComplete("), 2);
  assert.match(body(scene, "  const verifyCellTable = ("), /framebufferComplete\(/);
  assert.match(body(scene, "  const verifyTable = ("), /framebufferComplete\(/);
  assert.equal(count(scene, "verifyCellTable()"), 1);
  assert.equal(count(scene, "verifyTable("), 2);
  assert.equal(count(scene, "verifyTables()"), 1);
  const tables = body(scene, "  const verifyTables = (");
  assert.match(tables, /verifyCellTable\(\)/);
  assert.equal(count(tables, "verifyTable("), 2);
  assert.match(body(scene, "  const gpuBehind = ("), /if \(drained\) verifyTables\(\)/);
});

test("the meadow draws at most 60 frames a second while busy and rests when the site window loses focus", () => {
  const scene = source("./meadow/scene.ts");
  assert.match(scene, /const BUSY_FRAME_MS = 1000 \/ 60;/);
  assert.match(body(scene, "  const frame = ("), /busy \? BUSY_FRAME_MS : AMBIENT_FRAME_MS/);
  assert.match(body(scene, "  const schedule = ("), /if \(reducedMotion \|\| !windowFocused\) return pause\(\);/);
  assert.match(source("./meadow/boot.ts"), /restWhenUnfocused: true/);
  assert.doesNotMatch(source("./meadowApp.ts"), /restWhenUnfocused/);
});
