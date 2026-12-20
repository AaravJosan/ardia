import assert from "node:assert/strict";
import { test } from "node:test";
import { SnowDrift, driftBase, driftWidth } from "./meadow/drift.ts";

test("the bare tray collects only flakes crossing the top, where they land", () => {
  const drift = new SnowDrift();
  assert.equal(drift.height(42), 0);
  assert.equal(drift.land(0.5, -8, -4, 2), false);
  assert.equal(drift.land(0.5, -1, 3, 2), false);
  assert.equal(drift.land(0.5, 1, -5, 2), false);
  for (const x of [-1, 0, 1, 2]) assert.equal(drift.land(x, -7, 0, 2), false);
  assert.equal(drift.changed, false);
  assert.ok(drift.land(0.5, -3, -1, 2));
  assert.ok(drift.height(42) > drift.height(41));
  assert.ok(drift.height(41) > 0 && drift.height(38) === 0);
  assert.ok(drift.land(0.5, -4, -3, 2));
  assert.ok(drift.changed);
  assert.match(drift.path(), new RegExp(`L${driftWidth} ${driftBase}`));
  assert.equal(drift.changed, false);
});

test("sustained snowfall stays bounded and stops redrawing the full ridge", () => {
  const drift = new SnowDrift();
  function storm() {
    for (let i = 1; i < driftWidth; i++) drift.land(i / driftWidth, -20, 2, 3);
  }
  storm();
  const full = drift.path();
  storm();
  assert.equal(drift.changed, false);
  assert.equal(drift.path(), full);
  for (let i = 0; i <= 84; i++) assert.ok(drift.height(i) >= 0 && drift.height(i) < driftBase);
});
