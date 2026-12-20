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
  openWater?: boolean;
  skaterHeight?: number;
  lane?: [xRadius: number, zRadius: number, centerZ: number];
}

export function placeLake(mobs: Mobs, width: number, height: number, christmas: boolean, downloads: KeepOut[] = []): Lake | null {
  if (width <= 820) {
    const anchor = mobs.groundPoint(width * (christmas ? 0.53 : 0.508), height * 0.695);
    if (!anchor) return null;
    const rx = anchor.unit * Math.min(width * 0.157, height * 0.186);
    return { ...anchor, rx, rz: Math.min(rx * 1.85, anchor.z * 0.19) };
  }
  const bottom = downloads.reduce((edge, button) => Math.max(edge, button.bottom), 0);
  const y = Math.min(height * 0.754, Math.max(height * 0.707, bottom + height * 0.074));
  const anchor = mobs.groundPoint(width * 0.176, y);
  if (!anchor) return null;
  const centerZ = Math.max(-0.49, Math.min(-0.24, (y - bottom) / height * 3 - 0.625));
  return {
    ...anchor,
    rx: anchor.unit * width * 0.2,
    rz: anchor.z * (0.819 - y / height) / 0.249,
    skew: anchor.x / anchor.z,
    skaterHeight: anchor.unit * Math.max(0.034 * height, Math.min(0.079 * height, (y - bottom - 11) * 0.88)),
    lane: [Math.min(0.55, 0.422 + width / height * 0.08), 0.685 + centerZ, centerZ],
  };
}

export function placeBay(mobs: Mobs, width: number, height: number): Lake | null {
  const portrait = width / height < 0.9;
  const anchor = mobs.groundPoint(width * (portrait ? 0.815 : 0.831), height * (portrait ? 0.75 : 0.854));
  if (!anchor) return null;
  const rx = anchor.unit * Math.min(width * (portrait ? 0.201 : 0.18), height * 0.34);
  return { ...anchor, openWater: true, rx, rz: anchor.z * (portrait ? 0.235 : 0.344), skew: anchor.x / anchor.z };
}

export function lakeContact(lake: Lake, eye: Vec3, near: Vec3) {
  if (near[1] >= eye[1]) return null;
  const t = (lake.y - eye[1]) / (near[1] - eye[1]);
  const dz = eye[2] + (near[2] - eye[2]) * t - lake.z;
  const x = (eye[0] + (near[0] - eye[0]) * t - lake.x - (lake.skew ?? 0) * dz) / lake.rx;
  const z = dz / lake.rz;
  const u = lake.openWater ? Math.min(0, x) : x;
  return u * u + z * z <= 1 ? { x, z } : null;
}
