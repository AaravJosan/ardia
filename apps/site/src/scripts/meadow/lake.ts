import type { KeepOut, Mobs } from "./mobs.ts";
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

export function placeLake(mobs: Mobs, width: number, height: number, christmas: boolean, downloads: KeepOut[] = []): Lake | null {
  const mobile = width <= 820;
  const first = downloads[0];
  const center = first ? (first.left + first.right) / 2 : width * 0.175;
  const bottom = downloads.reduce((edge, button) => Math.max(edge, button.bottom), 0);
  const x = mobile ? width * (christmas ? 0.53 : 0.508) : Math.max(width * 0.164, Math.min(width * 0.208, center));
  const y = mobile ? height * 0.695 : Math.min(height * 0.843, Math.max(height * 0.79, bottom + height * 0.185));
  const anchor = mobs.groundPoint(x, y);
  if (!anchor) return null;
  const radius = mobile ? width * 0.157 : Math.min(width * 0.106, Math.max(0.11 * height, (y - bottom - 10) / 0.96));
  const rx = anchor.unit * Math.min(radius, height * 0.186);
  const rz = Math.min(rx * 1.85, anchor.z * (mobile ? 0.19 : 0.205));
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
