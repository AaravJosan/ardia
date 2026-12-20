import assert from "node:assert/strict";
import { test } from "node:test";
import { drawIceberg } from "./meadow/iceberg.ts";
import { lakeContact, placeBay, placeLake } from "./meadow/lake.ts";
import { CAMERA_HEIGHT, winterFraming } from "./meadow/layout.ts";
import { type Vec3 } from "./meadow/matrix.ts";
import { MOB_PART_LIMIT, Mobs } from "./meadow/mobs.ts";
import { Wanderer } from "./meadow/wanderer.ts";
import { PolarLandscape } from "./meadow/polar-landscape.ts";
import { drawSkater } from "./meadow/skater.ts";

test("winter wildlife fits the foreground with room for both Christmas controls", () => {
  for (const [width, height] of [[390, 844], [744, 1024], [1240, 820], [1920, 1080]]) {
    for (const holiday of [false, true]) {
      const mobs = new Mobs(true, true);
      const aspect = width / height;
      const framing = winterFraming(aspect);
      mobs.layout(framing, aspect, width, height);
      const bay = placeBay(mobs, width, height);
      assert.ok(bay && bay.skew);
      mobs.setBay(bay);
      const lake = placeLake(mobs, width, height, holiday);
      assert.ok(lake);
      assert.ok(lake.z - lake.rz > 1 && lake.z + lake.rz < 60);
      const eye: Vec3 = [0, CAMERA_HEIGHT, 0];
      assert.equal(lakeContact(lake, eye, [0, 1, 1]), null);
      assert.equal(lakeContact(lake, eye, [lake.x - 1.1 * lake.rx, lake.y, lake.z]), null);
      assert.deepEqual(lakeContact(lake, eye, [lake.x, lake.y, lake.z]), { x: 0, z: 0 });
      const dz = bay.rz / 2;
      const point = lakeContact(bay, eye, [bay.x + bay.skew * dz, bay.y, bay.z + dz]);
      assert.ok(point && Math.abs(point.x) < 1e-6 && Math.abs(point.z - 0.5) < 1e-6);
      assert.equal(lakeContact(bay, eye, [lake.x, lake.y, lake.z]), null);
      const landscape = new PolarLandscape(mobs, width, height, framing);
      mobs.setLake(lake.x, lake.z, lake.rx, lake.rz);
      mobs.step(0, 0);
      const walker = new Wanderer(mobs, width, height, 0, holiday);
      for (let i = 0; i <= 360; i++) {
        const z = walker.start + (walker.end - walker.start) * i / 360;
        const x = walker.xAt(z);
        assert.ok(Math.hypot((x - lake.x) / lake.rx, (z - lake.z) / lake.rz) > 1.05);
      }
      walker.step(mobs, 2);
      const birds = mobs.fill([0, 1, 0], 1);
      const deer = drawSkater(mobs, birds, lake, 0);
      const marine = drawIceberg(mobs, deer, bay, 8.8);
      const total = landscape.draw(mobs, marine, 0);
      assert.ok(deer > birds && marine > deer && total > marine && total + 80 <= MOB_PART_LIMIT);
    }
  }
});

test("winter sun clears phone copy with the wider lens", () => {
  for (const aspect of [390 / 844, 744 / 1024]) {
    for (const clear of [0.31, 0.36, 0.4, 0.45]) {
      const frame = winterFraming(aspect, clear, 0.69);
      const top = 0.5 - Math.tan(frame.sunCeiling + frame.sunRadius - frame.pitch) / (2 * Math.tan(frame.verticalFov / 2));
      assert.ok(top >= clear);
    }
  }
});
