import assert from "node:assert/strict";
import { test } from "node:test";
import { drawIceberg } from "./meadow/iceberg.ts";
import { lakeContact, placeLake } from "./meadow/lake.ts";
import { CAMERA_HEIGHT, framingFor } from "./meadow/layout.ts";
import { type Vec3 } from "./meadow/matrix.ts";
import { MOB_PART_LIMIT, Mobs } from "./meadow/mobs.ts";
import { drawSkater } from "./meadow/skater.ts";

test("winter wildlife fits the foreground with room for both Christmas controls", () => {
  for (const [width, height] of [[390, 844], [744, 1024], [1240, 820], [1920, 1080]]) {
    for (const holiday of [false, true]) {
      const mobs = new Mobs(true, true);
      const aspect = width / height;
      mobs.layout(framingFor(aspect, 0.35, 0.69), aspect, width, height);
      const lake = placeLake(mobs, width, height, holiday);
      assert.ok(lake);
      assert.ok(lake.z - lake.rz > 1 && lake.z + lake.rz < 60);
      const eye: Vec3 = [0, CAMERA_HEIGHT, 0];
      assert.equal(lakeContact(lake, eye, [0, 1, 1]), null);
      assert.equal(lakeContact(lake, eye, [lake.x - 1.1 * lake.rx, lake.y, lake.z]), null);
      assert.deepEqual(lakeContact(lake, eye, [lake.x, lake.y, lake.z]), { x: 0, z: 0 });
      mobs.setLake(lake.x, lake.z, lake.rx, lake.rz);
      mobs.step(0, 0);
      const birds = mobs.fill([0, 1, 0], 1);
      const deer = drawSkater(mobs, birds, lake, 0);
      const marine = drawIceberg(mobs, deer, lake, 0);
      assert.ok(deer > birds && marine > deer && marine + 80 <= MOB_PART_LIMIT);
    }
  }
});
