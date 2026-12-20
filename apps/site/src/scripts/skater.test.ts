import assert from "node:assert/strict";
import { test } from "node:test";
import { MOB_CONTACTS, MOB_FLOATS, MOB_PART_LIMIT, Mobs, meadowHeight } from "./meadow/mobs.ts";
import { drawSkater, skatePosition } from "./meadow/skater.ts";

const lake = { x: -0.7, z: 6, rx: 1.3, rz: 1.6, y: -0.03, unit: 0.005 };

test("the skater and its tracks follow the same closed circuit on the ice", () => {
  const mobs = new Mobs(false, true);
  for (let frame = 0; frame < 648; frame++) {
    const t = frame / 60;
    const [u, v] = skatePosition(t, lake);
    const [a, b] = skatePosition(t + 10.8, lake);
    assert.ok(Math.hypot(u - a, v - b) < 1e-10);
    assert.ok(Math.hypot(u, v) < 0.7);
    mobs.contactCount = 0;
    const end = drawSkater(mobs, 0, lake, t);
    assert.ok(end > 0 && end <= 65);
    const [x, z, yaw, lift] = mobs.data;
    assert.ok(Math.abs(x - lake.x - u * lake.rx) < 1e-6);
    assert.ok(Math.abs(z - lake.z - v * lake.rz) < 1e-6);
    assert.ok(Math.abs(meadowHeight(x, z) + lift - 0.02 - lake.y) < 1e-6);
    const [nextU, nextV] = skatePosition(t + 1 / 60, lake);
    assert.ok(Math.sin(yaw) * (nextU - u) * lake.rx + Math.cos(yaw) * (nextV - v) * lake.rz > 0);
    assert.deepEqual(mobs.contacts.slice(0, 2), mobs.data.slice(0, 2));
    assert.ok(mobs.data.subarray(0, end * MOB_FLOATS).every(Number.isFinite));
    let floor = Infinity;
    for (let i = 0; i < end; i++) {
      const offset = i * MOB_FLOATS;
      if (mobs.data[offset + 11] !== 0 || mobs.data[offset + 15] !== 0) continue;
      floor = Math.min(floor, mobs.data[offset + 5] + mobs.data[offset + 9] - mobs.data[offset + 13] / 2);
    }
    assert.ok(Math.abs(floor) < 1e-6);
  }
});

test("frozen poses are deterministic and a full instance buffer never draws a partial animal", () => {
  const mobs = new Mobs(true, true);
  mobs.data.fill(-1);
  mobs.contactCount = MOB_CONTACTS;
  const end = drawSkater(mobs, 12, lake, 0);
  assert.equal(mobs.contactCount, MOB_CONTACTS);
  assert.ok(mobs.data.slice(0, 12 * MOB_FLOATS).every((n) => n === -1));
  const still = mobs.data.slice();
  assert.equal(drawSkater(mobs, 12, lake, 0), end);
  assert.equal(drawSkater(mobs, MOB_PART_LIMIT - 1, lake, 1), MOB_PART_LIMIT - 1);
  assert.deepEqual(mobs.data, still);
});
