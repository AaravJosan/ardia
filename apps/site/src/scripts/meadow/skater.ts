import type { Lake } from "./lake.ts";
import { LakePose, piece } from "./lake-pose.ts";
import { MOB_CONTACTS, MOB_PART_LIMIT, MOB_PX, type Mobs } from "./mobs.ts";

const fur = "#af5c32";
const cinnamon = "#d28449";
const cream = "#fff0ce";
const velvet = "#653531";
const berry = "#dc2738";
const gold = "#ffbe48";
const body = [
  piece([9, 8.5, 17], [0, 2, 0], fur),
  piece([7.6, 2, 13], [0, -1.8, 0], cream),
  piece([8.5, 9, 7], [0, 4.8, 6.3], cinnamon),
  piece([6.6, 7, 3.2], [0, 3.6, 9.3], cream),
  piece([9.6, 3.2, 8.8], [0, 8, 7], berry, 0.08),
  piece([9.8, 0.8, 9], [0, 7.5, 7], gold),
  piece([3, 2.7, 2], [0, 6, 11.2], gold),
];
const scarf = [
  piece([2, 3.2, 13], [0, 0, -6], berry, 0.08),
  piece([2.2, 3.3, 1.3], [0, 0, -10.4], gold),
  piece([1.8, 2.1, 4.7], [0, 0.5, -13.4], berry, 0.08),
];
const tail = [piece([3.3, 3.6, 5], [0, 0, -1.8], cream)];
const head = [
  piece([9, 8.2, 8.5], [0, 2.4, 1.5], cinnamon),
  piece([7.2, 4.8, 5], [0, 1.1, 7], cream),
  piece([4.6, 3.6, 3.2], [0, 2.4, 10], "#ff2033", 0.55),
];
for (const side of [-1, 1]) {
  head.push(
    piece([1.6, 2.4, 2], [side * 4, 3, 5.2], "#291827"),
    piece([3.8, 2.7, 2.7], [side * 5.6, 4.5, -1.4], fur),
    piece([2.6, 1.3, 1.2], [side * 5.8, 4.5, -0.4], cream),
    piece([2, 5.3, 2], [side * 2.8, 8.3, -0.4], velvet),
    piece([4.5, 2, 7.6], [side * 4.1, 10.1, -2.3], velvet),
    piece([2, 4.2, 2], [side * 5.4, 12.4, -5.1], velvet),
    piece([1.8, 3.2, 1.8], [side * 3, 12.1, 0.6], velvet),
    piece([3.8, 1.8, 1.8], [side * 6.3, 12.6, -5.1], velvet),
    piece([1.8, 3.3, 1.8], [side * 7.4, 13.8, -5.1], velvet),
  );
}
const leg = [piece([2.7, 1, 2.8], [0, -0.5, 0], fur)];
const skate = [
  piece([3.5, 3, 3.7], [0, 2.6, 0], "#42263a"),
  piece([3.5, 2, 5.7], [0, 2, 1], "#42263a"),
  piece([3.6, 1.2, 3.9], [0, 4.1, 0], cream),
  piece([1.1, 1.2, 7.2], [0, 0.6, 1], "#b6eaff", 0.25),
];
const partCount = body.length + head.length + tail.length + scarf.length + 4 * (leg.length + skate.length);
const lap = (time: number) => (time * 2 * Math.PI) / 10.8;
const defaultLane = [0.64, 0.55, 0] as const;

export function skatingLane(lake: Lake) {
  return lake.lane ?? defaultLane;
}

export function skatePosition(time: number, lake: Lake): [number, number] {
  const angle = lap(time);
  const [xRadius, zRadius, centerZ] = skatingLane(lake);
  return [xRadius * Math.sin(angle), centerZ - zRadius * Math.cos(angle)];
}

export function drawSkater(mobs: Mobs, cursor: number, lake: Lake, time: number, jump = 0) {
  if (cursor + partCount > MOB_PART_LIMIT) return cursor;
  const [u, v] = skatePosition(time, lake);
  const [xRadius, zRadius] = skatingLane(lake);
  const scale = (lake.skaterHeight ?? lake.rx * 0.64) / (37 * MOB_PX);
  const angle = lap(time);
  const turn = Math.sin(angle);
  const dz = lake.rz * zRadius * turn;
  const yaw = Math.atan2(lake.rx * xRadius * Math.cos(angle) + (lake.skew ?? 0) * dz, dz);
  const push = Math.sin(6 * angle);
  const hip = 11.4 + jump * 6 + 0.75 * push * push;
  const lean = 0.055 + 0.12 * turn * turn + 0.09 * push;
  const pose = new LakePose(mobs, cursor, lake, scale).at(u, v, yaw);
  pose.draw(body, 0, hip, 0, 0, 0, lean);
  pose.draw(head, -10 * Math.sin(lean), hip + 10 * Math.cos(lean), 8.3, 0.3 * Math.cos(angle) - 0.16, 0.08 * Math.cos(12 * angle), lean * 0.5);
  pose.draw(tail, 0, hip + 4.7, -8, 0.35 * push, 0.45 + 0.25 * Math.sin(13 * angle));
  pose.draw(scarf, -8 * Math.sin(lean), hip + 8.4, 4, 0.14 * Math.cos(7 * angle), 0.21 + 0.15 * Math.sin(14 * angle), lean);
  for (const side of [-1, 1]) {
    for (const front of [-1, 1]) {
      const step = side * front * push;
      const kick = Math.max(0, -step) ** 2 + jump * 2.5;
      const dx = side * 3.5 * kick;
      const dy = hip - 3.8 - 2.6 * kick;
      const dz = 3.5 * step;
      const sx = side * 3;
      const sz = front * 6;
      pose.draw(leg, sx, hip, sz, 0, -Math.atan2(dz, dy), Math.atan2(dx, Math.hypot(dy, dz)), Math.hypot(dx, dy, dz));
      pose.draw(skate, sx + dx, 2.6 * kick, sz + dz, side * kick * 0.48);
    }
  }
  if (mobs.contactCount < MOB_CONTACTS) {
    mobs.contacts.set([pose.x, pose.z, 15 * scale * MOB_PX, 0.85], mobs.contactCount++ * 4);
  }
  return pose.cursor;
}
