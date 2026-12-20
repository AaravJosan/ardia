export const driftWidth = 420;
export const driftBase = 14;
const step = 5;
const segments = driftWidth / step;

function ridge(i: number) {
  return Math.sin(i * 0.31) * 1.8 + Math.cos(i * 0.73) * 1.1 + Math.sin(i * 1.61) * 0.6;
}

export class SnowDrift {
  private readonly heights = new Float64Array(segments + 1);

  height(i: number) {
    return this.heights[i] * Math.min(1, i / 4, (segments - i) / 4);
  }

  changed = false;

  land(fraction: number, from: number, to: number, radius: number) {
    if (fraction <= 0 || fraction >= 1 || to <= from) return false;
    const index = Math.round(fraction * segments);
    const surface = -this.height(index) - radius;
    if (from > surface || to < surface) return false;
    for (let i = Math.max(1, index - 2); i <= Math.min(segments - 1, index + 2); i++) {
      const amount = radius * 0.8 * Math.exp(-0.52 * (i - index) ** 2);
      const next = Math.min(9 + ridge(i), this.heights[i] + amount);
      if (this.heights[i] !== next) this.changed = true;
      this.heights[i] = next;
    }
    return true;
  }

  path() {
    this.changed = false;
    let line = `M0 ${driftBase}`;
    for (const direction of [1, -1]) {
      const edge = (i: number) => direction > 0
        ? driftBase - this.height(i)
        : driftBase + Math.min(this.height(i) * 0.47, 2 + ridge(i) * 0.32);
      for (let n = 1; n < segments; n++) {
        const i = direction > 0 ? n : segments - n;
        const y = edge(i);
        const mid = (y + edge(i + direction)) / 2;
        line += `Q${i * step} ${y.toFixed(1)} ${(i + direction / 2) * step} ${mid.toFixed(1)}`;
      }
      line += `L${direction > 0 ? driftWidth : 0} ${driftBase}`;
    }
    return line + "Z";
  }
}
