import type { Lake } from "./lake.ts";
import { LakePose, piece } from "./lake-pose.ts";
import { MOB_PART_LIMIT, MOB_PX, type Mobs } from "./mobs.ts";

const snow = "#fffcf4";
const ice = "#bbe7f9";
const ink = "#172139";
const pearl = "#f5f6eb";

const floe = [
  piece([43, 4, 19], [0, 0.2, 0], "#549cc4"),
  piece([36, 4, 24], [-1, 1.1, 0], "#80c2e0"),
  piece([30, 5.5, 22], [-3, 1.8, 0], ice),
  piece([38, 2.5, 18], [0, 4.2, -1], "#dcf3ff"),
  piece([28, 1.3, 19], [-3, 5.3, -1], snow),
  piece([11, 2.7, 5], [6, 2.4, -10], "#a9dfed"),
  piece([7, 1, 5], [5, 4, -10], "#effbff"),
  piece([6, 4, 10], [-20, 1.4, 1], "#85c6e9"),
  piece([8, 1, 8], [-19, 3.8, 1], ice),
  piece([13, 9, 12], [13, 6, 4], "#94cce8"),
  piece([9, 12, 9], [14, 7.4, 4], "#b5ddf6"),
  piece([5, 15, 7], [15, 8.1, 5], "#d6f3fd"),
  piece([5.5, 1.4, 7.4], [15, 15.9, 5], snow),
  piece([4, 5, 6], [19, 6, 1], "#d2ebfc"),
  piece([4.5, 1, 6], [19, 8.8, 1], snow),
  piece([5, 1.8, 4], [-23, 0.1, -8], "#bee5fa"),
  piece([3, 1.2, 2], [13, 0.2, -14], "#e8f9ff"),
];

const seal = [
  piece([14, 6.8, 8], [-1, 9.1, -1], "#8e98ac"),
  piece([10, 3, 8.3], [-2, 7.4, -1], "#dcdde1"),
  piece([6, 5, 6], [6, 8.5, -1], "#8593a6"),
  piece([7, 2, 3], [10, 7.5, -2.8], "#68768c"),
  piece([7, 2, 3], [11, 7.4, 0.5], "#73839c"),
  piece([6, 6, 7], [-6, 11, -2], "#a1acbc"),
  piece([4, 5, 7.3], [-7, 10.7, -2], "#cdd2db"),
  piece([2, 1.4, 1], [0, 10.2, -4.8], "#6e7e98"),
  piece([1.4, 1, 1], [3.5, 11.1, -4.6], "#748098"),
  piece([1.5, 1.3, 1.8], [0.5, 12.1, -2], "#657894"),
];
const flipper = [piece([6, 1.6, 2.4], [2.7, 0, 0], "#596980")];
const face = [
  piece([8.5, 7.5, 7.5], [0, 1.4, 0], "#a9b3c3"),
  piece([7, 2, 6], [0, 4.6, -0.3], "#b6c2cd"),
  piece([7.5, 5, 3], [0, 0.5, -3], "#cbd2da"),
  piece([2, 1.5, 1.6], [0, 0.6, -5.4], ink),
];
for (const side of [-1, 1]) {
  face.push(
    piece([1.8, 2, 1.2], [side * 2.6, 2.2, -4.2], ink),
    piece([0.6, 0.6, 0.5], [side * 2.6 - 0.2, 2.65, -4.8], snow),
    piece([2.8, 2.7, 1.5], [side * 1.2, -0.1, -4.9], "#f9edde"),
    piece([3.3, 0.35, 0.45], [side * 3.6, 0.2, -5.2], snow),
    piece([3, 0.3, 0.4], [side * 3.3, -0.7, -5.2], pearl),
  );
}

const orca = [
  piece([19, 8.8, 8.8], [0, 0, 0], ink),
  piece([14, 2.8, 8], [0, 4.1, 0], "#1f2d45"),
  piece([6, 7.6, 7.7], [9, -0.5, 0], ink),
  piece([4, 5, 6], [11.8, -1, 0], ink),
  piece([19, 2.4, 8.2], [1, -4.4, 0], pearl),
  piece([9, 1.8, 7.8], [8, -3.7, 0], pearl),
  piece([4.7, 1.2, 6], [11.7, -3.1, 0], pearl),
  piece([6, 6, 6], [-10.5, -0.5, 0], ink),
  piece([5, 4.2, 4.2], [-14, -0.8, 0], ink),
  piece([6, 3.8, 2.2], [-2, 6, 0], "#142139"),
  piece([4, 4, 1.7], [-3, 8.5, 0], "#182439"),
  piece([2.1, 3.2, 1.4], [-4.1, 11.5, 0], ink),
];
const flukes = [piece([5, 2.8, 3.4], [-2, 0, 0], ink)];
for (const side of [-1, 1]) {
  orca.push(
    piece([5, 2.8, 1.2], [6, 1.1, side * 4.1], snow),
    piece([2.6, 1.8, 1.1], [8, 1.6, side * 4.1], snow),
    piece([4, 2.4, 1], [-6, -3.1, side * 4.1], pearl),
    piece([5, 1.8, 4.4], [0, -2.9, side * 5.3], ink),
    piece([4, 1.6, 3], [-2, -3.6, side * 7.4], ink),
  );
  flukes.push(piece([4, 1.6, 6], [-4.5, 0, side * 3], ink), piece([3, 1, 4], [-6.5, 0, side * 6], ink));
}

const fish = [
  piece([5.5, 3.3, 2.3], [0, 0, 0], "#ff944f"),
  piece([4.5, 1, 2.4], [0, -1.3, 0], "#ffda93"),
  piece([2.3, 2.4, 2], [2.3, 0, 0], "#f17b49"),
  piece([2, 3.7, 1.2], [-3.7, 0, 0], "#ee6645"),
  piece([0.86, 0.86, 2.5], [1.9, 0.45, 0], ink),
];

const count = floe.length + seal.length + flipper.length + face.length + orca.length + flukes.length + 2 * fish.length;
const phase = (time: number) => time * Math.PI / 4.8;

export function wakePosition(time: number): [number, number] {
  const a = phase(time);
  return [0.46 + 0.18 * Math.sin(a), -0.34 - 0.06 * Math.cos(a)];
}

export function drawIceberg(mobs: Mobs, cursor: number, lake: Lake, time: number) {
  if (cursor + count > MOB_PART_LIMIT) return cursor;
  const unit = lake.rx / 100;
  const scale = unit / MOB_PX;
  const a = phase(time);
  const [wx, wz] = wakePosition(time);
  const bob = Math.sin(time * 1.7) * 0.43;
  const alert = Math.cos(a) ** 4;
  const pose = new LakePose(mobs, cursor, lake, scale);
  pose.at(0.49 + 0.012 * Math.sin(time * 0.8), 0.31);
  pose.draw(floe, 0, bob, 0);
  pose.draw(seal, 0, bob + 0.16 * Math.sin(time * 3.2), 0);
  pose.draw(flipper, -3.6, 9.4 + bob, -5.6, 0.24, 0, -0.68 + 0.5 * alert * Math.sin(time * 6));
  pose.draw(face, -8.2, 13.4 + bob + 1.1 * alert, -2.7, 0.22 - 0.74 * Math.sin(a), -0.22 * alert, 0.09 * Math.cos(a));

  const yaw = Math.atan2(-0.06 * lake.rz * Math.sin(a), 0.18 * lake.rx * Math.cos(a));
  const rise = 4.2 - 21 * Math.sin(a) ** 4;
  const roll = -0.38 * Math.sin(2 * a);
  pose.at(wx, wz, yaw);
  pose.draw(orca, 0, rise, 0, 0, 0, roll);
  pose.draw(flukes, -14.8 * Math.cos(roll), rise - 0.8 - 14.8 * Math.sin(roll), 0, 0, 0, roll + 0.33 * Math.sin(time * 4));

  for (let i = 0; i < 2; i++) {
    const lead = a + 0.68 + i * 0.27;
    const flight = Math.atan(Math.tan(a + 0.08 - 0.28 * i));
    const fx = 0.46 + 0.34 * Math.sin(lead);
    const fz = -0.37 - 0.05 * Math.cos(lead) + i * 0.095;
    const heading = Math.atan2(-0.05 * lake.rz * Math.sin(lead), 0.34 * lake.rx * Math.cos(lead));
    const jump = Math.max(-7, 10 + 2 * i - 24 * flight * flight);
    pose.at(fx, fz, heading).draw(fish, 0, jump, 0, 0, 0, -Math.atan(2 * flight));
  }
  return pose.cursor;
}
