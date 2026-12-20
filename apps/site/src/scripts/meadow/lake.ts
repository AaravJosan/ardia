import type { Mobs } from "./mobs.ts";
import type { Vec3 } from "./matrix.ts";

export interface Lake {
  x: number;
  y: number;
  z: number;
  unit: number;
  rx: number;
  rz: number;
  skew?: number;
}

export function placeLake(mobs: Mobs, width: number, height: number, christmas: boolean): Lake | null {
  const portrait = width / height < 0.9;
  const xShare = portrait ? (christmas ? 0.53 : 0.508) : 0.511;
  const yShare = portrait ? 0.695 : 0.79;
  const anchor = mobs.groundPoint(width * xShare, height * yShare);
  if (!anchor) return null;
  const rx = anchor.unit * Math.min(width * (portrait ? 0.157 : 0.123), height * 0.205);
  const rz = Math.min(rx * 1.85, anchor.z * (portrait ? 0.19 : 0.235));
  return { ...anchor, rx, rz };
}

export function placeBay(mobs: Mobs, width: number, height: number): Lake | null {
  const portrait = width / height < 0.9;
  const anchor = mobs.groundPoint(width * (portrait ? 0.815 : 0.831), height * (portrait ? 0.75 : 0.854));
  if (!anchor) return null;
  const rx = anchor.unit * Math.min(width * (portrait ? 0.201 : 0.18), height * 0.34);
  return { ...anchor, rx, rz: anchor.z * (portrait ? 0.235 : 0.344), skew: anchor.x / anchor.z };
}

export function lakeContact(lake: Lake, eye: Vec3, near: Vec3) {
  if (near[1] >= eye[1]) return null;
  const t = (lake.y - eye[1]) / (near[1] - eye[1]);
  const dz = eye[2] + (near[2] - eye[2]) * t - lake.z;
  const x = (eye[0] + (near[0] - eye[0]) * t - lake.x - (lake.skew ?? 0) * dz) / lake.rx;
  const z = dz / lake.rz;
  const u = lake.skew === undefined ? x : Math.min(0, x);
  return u * u + z * z <= 1 ? { x, z } : null;
}
