import assert from "node:assert/strict";
import { test } from "node:test";
import { lakeDistance, placeBay, placeLake } from "./meadow/lake.ts";
import { CAMERA_HEIGHT, winterFraming } from "./meadow/layout.ts";
import { lookFrom, multiply, perspective, transformPoint, type Vec3 } from "./meadow/matrix.ts";
import { meadowHeight, MOB_FLOATS, MOB_PART_LIMIT, MOB_PX, Mobs } from "./meadow/mobs.ts";
import { PolarLandscape } from "./meadow/polar-landscape.ts";
import { SantaDelivery } from "./meadow/sleigh.ts";

const sizes = [[320, 748], [390, 844], [768, 1024], [820, 748], [914, 802], [1440, 900], [1920, 1080]];

test("Santa crosses right to left, brakes on snow, leaves three presents and clears the screen before repeating", () => {
  for (const [width, height] of sizes) {
    const aspect = width / height;
    const frame = winterFraming(aspect, 0.4, 0.55);
    const mobs = new Mobs(false, true);
    mobs.layout(frame, aspect, width, height);
    const lake = placeLake(mobs, width, height, true);
    const bay = placeBay(mobs, width, height);
    assert.ok(lake && bay);
    const view = multiply(perspective(frame.verticalFov, aspect, 0.2, 40000), lookFrom([0, CAMERA_HEIGHT, 0], frame.yaw, frame.pitch));
    const delivery = new SantaDelivery(mobs, width, height);
    const draw = (time: number) => {
      mobs.contactCount = 0;
      const end = delivery.draw(mobs, 0, time, false);
      assert.ok(end <= delivery.capacity);
      return end;
    };
    const { data } = mobs;
    const root = (): Vec3 => [data[0], meadowHeight(data[0], data[1]) - 0.02 + data[3] + data[5] * MOB_PX, data[1]];
    const flight = draw(0);
    assert.ok(transformPoint(view, ...root())[0] > 1);
    let lastX = Infinity;
    for (let i = 0; i <= 16 * 60; i++) {
      draw(i / 60);
      assert.ok(data[0] <= lastX);
      lastX = data[0];
    }
    assert.ok(transformPoint(view, ...root())[0] < -1);
    assert.equal(draw(7), flight);
    const stopped = root();
    assert.equal(mobs.contactCount, 2);
    for (let i = 1; i <= 3; i++) {
      assert.equal(draw(6.6 + 0.66 * i), flight + 5 * i);
      assert.deepEqual(root(), stopped);
    }
    draw(10);
    assert.equal(mobs.contactCount, 5);
    for (let i = 0; i < mobs.contactCount; i++) {
      const x = mobs.contacts[i * 4];
      const z = mobs.contacts[i * 4 + 1];
      assert.ok(lakeDistance(lake, x, z) > 1 && lakeDistance(bay, x, z) > 1);
    }
    const presents = data.slice(flight * MOB_FLOATS, (flight + 15) * MOB_FLOATS);
    draw(13);
    assert.ok(root()[1] > stopped[1]);
    assert.equal(draw(17), 15);
    assert.equal(mobs.contactCount, 3);
    for (let gift = 0; gift < 3; gift++) {
      const i = gift * 5 * MOB_FLOATS;
      assert.deepEqual(data.slice(i, i + 16), presents.slice(i, i + 16));
      const bottom = data[i + 3] - 0.02 + MOB_PX * (data[i + 5] - data[i + 13] / 2);
      assert.ok(Math.abs(bottom) < 1e-5);
    }
    assert.equal(draw(20.99), 0);
    assert.equal(draw(21), flight);
  }
});

test("Christmas replaces the flock and keeps the landed delivery still under reduced motion", () => {
  const mobs = new Mobs(true, true);
  const frame = winterFraming(1.5);
  mobs.layout(frame, 1.5, 1200, 800);
  const polar = new PolarLandscape(mobs, 1200, 800, frame, true);
  const ordinary = new PolarLandscape(mobs, 1200, 800, frame);
  const draw = (landscape: PolarLandscape, t: number, still: boolean) => {
    mobs.contactCount = 0;
    const end = landscape.draw(mobs, 0, t, undefined, still);
    return mobs.data.slice(0, end * MOB_FLOATS);
  };
  const parked = draw(polar, 0, true);
  assert.deepEqual(draw(polar, 18, true), parked);
  assert.deepEqual(draw(polar, 9.8, false), parked);
  const emptySky = draw(polar, 20.99, false);
  const birds = draw(ordinary, 0, false);
  assert.equal(birds.length, emptySky.length + 15 * MOB_FLOATS);
  assert.deepEqual(birds.slice(0, emptySky.length), emptySky);
  assert.equal(polar.draw(mobs, MOB_PART_LIMIT - 1, 9), MOB_PART_LIMIT - 1);
});
