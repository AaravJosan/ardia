import assert from "node:assert/strict";
import { test } from "node:test";
import { drawIceberg, wakePosition } from "./meadow/iceberg.ts";
import { MOB_FLOATS, MOB_PART_LIMIT, MOB_PX, Mobs, meadowHeight } from "./meadow/mobs.ts";

const lake = { x: 0.4, z: 4, rx: 1.2, rz: 0.6, y: 0.15, unit: 0.005 };

test("the seal, surfacing orca and leaping fish stay on the open-water side through the chase", () => {
  const mobs = new Mobs(false, true);
  let breach = false;
  let dive = false;
  let jumpedAhead = false;
  for (let frame = 0; frame < 576; frame++) {
    const time = frame / 60;
    const [u, v] = wakePosition(time);
    const [nextU, nextV] = wakePosition(time + 9.6);
    assert.ok(Math.hypot(u - nextU, v - nextV) < 1e-10);
    const end = drawIceberg(mobs, 0, lake, time);
    assert.ok(end > 0 && end <= 100);
    const { data } = mobs;
    assert.ok(data.subarray(0, end * MOB_FLOATS).every(Number.isFinite));
    let heading = 0;
    let highest = -Infinity;
    let headAboveIce = false;
    for (let i = 0; i < end * MOB_FLOATS; i += MOB_FLOATS) {
      const x = (data[i] - lake.x) / lake.rx;
      const z = (data[i + 1] - lake.z) / lake.rz;
      assert.ok(x > 0.08 && x < 0.88 && Math.hypot(x, z) < 0.92);
      assert.ok(Math.abs(meadowHeight(data[i], data[i + 1]) + data[i + 3] - 0.02 - lake.y) < 1e-6);
      const height = (data[i + 5] + data[i + 9] + data[i + 13] / 2) * MOB_PX;
      if (z > 0 && data[i + 7] !== 0 && height > 0.15 * lake.rx) headAboveIce = true;
      if (Math.hypot(x - u, z - v) < 1e-6) {
        highest = Math.max(highest, height);
        heading = Math.cos(data[i + 2]);
      } else if (z < 0 && height > 0.07 * lake.rx && (x - u) * heading > 0.18) {
        jumpedAhead = true;
      }
    }
    assert.ok(headAboveIce);
    assert.ok(Number.isFinite(highest));
    breach ||= highest > 0.1 * lake.rx;
    dive ||= highest < 0;
  }
  assert.ok(breach && dive && jumpedAhead);
});

test("the frozen iceberg scene is stable and cannot overwrite other animals or overflow its budget", () => {
  const mobs = new Mobs(true, true);
  mobs.data.fill(-1);
  const start = 30;
  const end = drawIceberg(mobs, start, lake, 0);
  const still = mobs.data.slice();
  assert.ok(still.subarray(0, start * MOB_FLOATS).every((value) => value === -1));
  assert.ok(still.subarray(end * MOB_FLOATS).every((value) => value === -1));
  assert.equal(drawIceberg(mobs, start, lake, 0), end);
  assert.equal(drawIceberg(mobs, MOB_PART_LIMIT - 1, lake, 2), MOB_PART_LIMIT - 1);
  assert.deepEqual(mobs.data, still);
});
