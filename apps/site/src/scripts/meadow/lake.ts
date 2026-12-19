import type { Mobs } from "./mobs.ts";
import type { Vec3 } from "./matrix.ts";

export function placeLake(mobs: Mobs, width: number, height: number, christmas: boolean) {
  const portrait = width / height < 0.9;
  const xShare = portrait ? (christmas ? 0.64 : 0.585) : 0.675;
  const yShare = portrait ? 0.735 : christmas ? 0.76 : 0.812;
  const anchor = mobs.groundPoint(width * xShare, height * yShare);
  if (!anchor) return null;
  const { unit, z } = anchor;
  const rx = unit * Math.min(width * (portrait ? (christmas ? 0.285 : 0.355) : 0.233), height * 0.42);
  const rz = Math.min(rx * 1.35, z * (portrait ? 0.25 : christmas ? 0.245 : 0.32));
  return { ...anchor, rx, rz };
}

export type Lake = NonNullable<ReturnType<typeof placeLake>>;

export function lakeContact(lake: Lake, eye: Vec3, near: Vec3) {
  if (near[1] >= eye[1]) return null;
  const t = (lake.y - eye[1]) / (near[1] - eye[1]);
  const x = (eye[0] + (near[0] - eye[0]) * t - lake.x) / lake.rx;
  const z = (eye[2] + (near[2] - eye[2]) * t - lake.z) / lake.rz;
  return x * x + z * z <= 1 ? { x, z } : null;
}
