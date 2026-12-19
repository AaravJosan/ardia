import assert from "node:assert/strict";
import { test } from "node:test";
import { placeLake } from "./meadow/lake.ts";
import { framingFor } from "./meadow/layout.ts";
import { MOB_FLOATS, MOB_KINDS, Mobs } from "./meadow/mobs.ts";

function colony(width: number, height: number, reduced: boolean) {
  const mobs = new Mobs(reduced, true);
  const aspect = width / height;
  const phone = width < 700;
  mobs.layout(framingFor(aspect, phone ? 0.36 : 0, 0.65), aspect, width, height);
  const text = { left: 0, top: 0, right: phone ? width : 0.48 * width, bottom: (phone ? 0.36 : 0.67) * height };
  const controls = { left: 0, top: 0.8 * height, right: width, bottom: height };
  mobs.setKeepOut(phone ? [text, controls] : [text], { ...text, bottom: height });
  return mobs;
}

test("winter has penguin families through the night, with no change to the regular cast", () => {
  assert.ok(MOB_KINDS.includes("sheep"));
  assert.ok(!MOB_KINDS.includes("penguin"));
  for (const [width, height] of [[1240, 820], [1440, 900], [390, 844]]) {
    const mobs = colony(width, height, true);
    mobs.step(0, 0);
    const group = mobs.footprints();
    assert.deepEqual(group.map((item) => item.kind), width < 700 ? ["penguin", "chick"] : ["penguin", "chick", "penguin", "chick"]);
    assert.ok(group[0].y - group[0].top > group[1].y - group[1].top);
    assert.ok(group.every((bird) => bird.top > height * 0.36 && bird.y < height * (width < 700 ? 0.8 : 0.96)));
    const count = mobs.fill([0, 1, 0], 1);
    assert.ok(count > 0 && count <= 80);
    const pose = mobs.data.slice(0, count * MOB_FLOATS);
    mobs.step(0, 1);
    assert.equal(mobs.fill([0, 1, 0], 1), count);
    assert.deepEqual(mobs.data.slice(0, count * MOB_FLOATS), pose);
  }
});

test("waddling birds stay on the snow as the shoreline moves", () => {
  for (const [width, height] of [[1240, 820], [390, 844]]) {
    const mobs = colony(width, height, false);
    const phone = width < 700;
    const lake = placeLake(mobs, width, height, false);
    assert.ok(lake);
    const { rx, rz } = lake;
    let { x, z } = lake;
    mobs.setLake(x, z, rx, rz);
    let waddled = false;
    for (let step = 0; step < 900; step++) {
      if (step === 450) {
        x = mobs.contacts[0];
        z = mobs.contacts[1];
        mobs.setLake(x, z, rx, rz);
      }
      mobs.step(0.1, step / 900);
      const count = mobs.fill([1, 1, 0], 1);
      assert.ok(count <= 80);
      if (step === 40) assert.equal(mobs.contactCount, phone ? 2 : 4);
      if (count && Math.abs(mobs.data[15]) > 0.05) waddled = true;
      for (let i = 0; i < mobs.contactCount; i++) {
        const u = (mobs.contacts[4 * i] - x) / rx;
        const v = (mobs.contacts[4 * i + 1] - z) / rz;
        assert.ok(u * u + v * v > 1);
      }
    }
    assert.ok(waddled);
  }
});
