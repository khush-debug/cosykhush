// Off-main-thread procedural grass generator for Khush XP.
// Streams transferable Float32Array chunks (zero-copy) so startup never blocks the main thread.
const GROUND0 = -262;
function mulberry32(a) {
  return function () {
    a |= 0; a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function groundY(x, z) {
  const d = -z;
  let t1 = (d + 900) / 6300; if (t1 < 0) t1 = 0; else if (t1 > 1) t1 = 1;
  let t2 = (d + 500) / 5500; if (t2 < 0) t2 = 0; else if (t2 > 1) t2 = 1;
  let h = 300 * (t1 * t1 * (3 - 2 * t1));
  h += -Math.tanh(x * 0.0003125) * 120 * (t2 * t2 * (3 - 2 * t2));
  h += 14 * Math.sin(x * 0.0017 + d * 0.0009) + 9 * Math.sin(x * 0.0043 - d * 0.0021 + 1.3);
  if (d > 5600) { const over = d - 5600; h -= over * over * 0.00009; }
  return GROUND0 + h;
}
function writeBlade(mats, cols, i, px, py, pz, rx, ry, rz, sx, sy, sz, cr, cg, cb) {
  const hx = rx * 0.5, hy = ry * 0.5, hz = rz * 0.5;
  const cx = Math.cos(hx), sxr = Math.sin(hx);
  const cy = Math.cos(hy), syr = Math.sin(hy);
  const cz = Math.cos(hz), szr = Math.sin(hz);
  const qx = sxr * cy * cz + cx * syr * szr;
  const qy = cx * syr * cz - sxr * cy * szr;
  const qz = cx * cy * szr + sxr * syr * cz;
  const qw = cx * cy * cz - sxr * syr * szr;
  const x2 = qx + qx, y2 = qy + qy, z2 = qz + qz;
  const xx = qx * x2, xy = qx * y2, xz = qx * z2;
  const yy = qy * y2, yz = qy * z2, zz = qz * z2;
  const wx = qw * x2, wy = qw * y2, wz = qw * z2;
  const o = i * 16;
  mats[o]      = (1 - (yy + zz)) * sx;
  mats[o + 1]  = (xy + wz) * sx;
  mats[o + 2]  = (xz - wy) * sx;
  mats[o + 3]  = 0;
  mats[o + 4]  = (xy - wz) * sy;
  mats[o + 5]  = (1 - (xx + zz)) * sy;
  mats[o + 6]  = (yz + wx) * sy;
  mats[o + 7]  = 0;
  mats[o + 8]  = (xz + wy) * sz;
  mats[o + 9]  = (yz - wx) * sz;
  mats[o + 10] = (1 - (xx + yy)) * sz;
  mats[o + 11] = 0;
  mats[o + 12] = px;
  mats[o + 13] = py;
  mats[o + 14] = pz;
  mats[o + 15] = 1;
  const co = i * 3;
  cols[co]     = cr;
  cols[co + 1] = cg;
  cols[co + 2] = cb;
}

self.onmessage = (ev) => {
  const { kind, count, camZ, seed = 7, halfFov = 0.75, chunkSize = 8000 } = ev.data || {};
  if (kind !== 'grass') return;
  const rng = mulberry32(seed);
  const invMin = 1 / 430, invMax = 1 / 7400, invSpan = invMin - invMax;
  const TAU = Math.PI * 2;
  let start = 0;
  while (start < count) {
    const n = Math.min(chunkSize, count - start);
    const mats = new Float32Array(n * 16);
    const cols = new Float32Array(n * 3);
    for (let i = 0; i < n; i++) {
      const L = 1 / (invMax + invSpan * rng());
      const z = camZ - L;
      const halfW = L * halfFov + 260;
      const x = (rng() * 2 - 1) * halfW;
      const y = groundY(x, z);
      const f = Math.max(0.85, Math.pow(L / 1250, 0.62));
      const h = (11 + rng() * 15 + (rng() < 0.08 ? 10 : 0)) * f;
      const w = (1.7 + rng() * 1.5) * f;
      const rx = (rng() - 0.5) * 0.7;
      const ry = rng() * TAU;
      const rz = (rng() - 0.5) * 0.7;
      const b = 0.78 + rng() * 0.42;
      const hs = (rng() - 0.5) * 0.16;
      writeBlade(mats, cols, i, x, y - 1.5 * f, z, rx, ry, rz, w, h, w, b * (1 + hs), b, b * (1 - hs * 1.5));
    }
    self.postMessage(
      { kind: 'chunk', start, n, total: count, mats, cols },
      [mats.buffer, cols.buffer]
    );
    start += n;
  }
  self.postMessage({ kind: 'done', total: count });
};
