// Khush XP spike — procedural world: sky, cumulus clouds, rolling hill, instanced grass.
import * as THREE from 'three';

// ------------------------------------------------------------------ util
export function mulberry32(a) {
  return function () {
    a |= 0; a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

// Three's ACES fit, in JS, so unlit colours (sky, clouds) can be authored in display sRGB.
function acesJS(r, g, b, exposure) {
  const e = exposure / 0.6; r *= e; g *= e; b *= e;
  const i0 = 0.59719 * r + 0.35458 * g + 0.04823 * b;
  const i1 = 0.07600 * r + 0.90834 * g + 0.01566 * b;
  const i2 = 0.02840 * r + 0.13383 * g + 0.83777 * b;
  const f = (v) => (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081);
  const a0 = f(i0), a1 = f(i1), a2 = f(i2);
  const cl = (v) => Math.min(1, Math.max(0, v));
  return [cl(1.60475 * a0 - 0.53108 * a1 - 0.07367 * a2), cl(-0.10208 * a0 + 1.10813 * a1 - 0.00605 * a2), cl(-0.00327 * a0 - 0.07276 * a1 + 1.07602 * a2)];
}
// display sRGB hex -> scene-linear colour that lands on that hex after ACES
export function preTone(hex, exposure = 1) {
  const t = new THREE.Color(hex); // linear
  const target = [t.r, t.g, t.b];
  let x = [...target].map((v) => Math.max(v, 1e-4));
  for (let it = 0; it < 80; it++) {
    const y = acesJS(x[0], x[1], x[2], exposure);
    for (let k = 0; k < 3; k++) x[k] = Math.max(1e-5, x[k] * Math.pow(Math.max(target[k], 1e-5) / Math.max(y[k], 1e-5), 0.7));
  }
  return new THREE.Color(x[0], x[1], x[2]);
}

// ------------------------------------------------------------------ automatic performance profiles
// Shared by main.js (desktop) and room.js (cosy room) with zero extra HTTP requests.
export const PERF_ORDER = ['ultra', 'balanced', 'lite', 'potato'];
export const PERF_PROFILES = {
  ultra:    { name: 'ultra',    dprCap: 1.25, roomDprCap: 1.0, msaa: 4, bloom: true,  grain: true,  shadowSize: 2048, fxShadowSize: 1024, terrain: [220, 156], grassDesktop: 180000, grassMobile: 110000, grassRoom: 75000, slabBevel: 6, slabCurve: 10, targetFps: 60 },
  balanced: { name: 'balanced', dprCap: 1.0,  roomDprCap: 0.9, msaa: 0, bloom: true,  grain: true,  shadowSize: 1024, fxShadowSize: 512,  terrain: [150, 108], grassDesktop: 95000,  grassMobile: 58000,  grassRoom: 45000, slabBevel: 4, slabCurve: 8,  targetFps: 45 },
  lite:     { name: 'lite',     dprCap: 0.85, roomDprCap: 0.8, msaa: 0, bloom: false, grain: false, shadowSize: 512,  fxShadowSize: 256,  terrain: [100, 72],  grassDesktop: 42000,  grassMobile: 26000,  grassRoom: 22000, slabBevel: 2, slabCurve: 6,  targetFps: 30 },
  potato:   { name: 'potato',   dprCap: 0.72, roomDprCap: 0.72, msaa: 0, bloom: false, grain: false, shadowSize: 512, fxShadowSize: 256,  terrain: [64, 48],   grassDesktop: 14000,  grassMobile: 10000,  grassRoom: 10000, slabBevel: 1, slabCurve: 4,  targetFps: 24 },
};
export function detectProfile({ mobile = false, room = false, shot = false } = {}) {
  if (shot) return PERF_PROFILES.ultra;
  try {
    const q = new URLSearchParams(location.search).get('perf');
    if (q && PERF_PROFILES[q.toLowerCase()]) return PERF_PROFILES[q.toLowerCase()];
  } catch (_) {}
  const cores = navigator.hardwareConcurrency || 4;
  const mem = navigator.deviceMemory || 4;
  const reduced = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (reduced || cores <= 2 || mem <= 2) return PERF_PROFILES.potato;
  if (mobile || room || cores <= 4 || mem <= 4) return PERF_PROFILES.balanced;
  return PERF_PROFILES.ultra;
}

// ------------------------------------------------------------------ terrain height (world units = CSS px at the desktop plane)
export const GROUND0 = -262;
export function groundY(x, z) {
  const d = -z;
  let t1 = (d + 900) / 6300; if (t1 < 0) t1 = 0; else if (t1 > 1) t1 = 1;
  let t2 = (d + 500) / 5500; if (t2 < 0) t2 = 0; else if (t2 > 1) t2 = 1;
  let h = 300 * (t1 * t1 * (3 - 2 * t1));
  h += -Math.tanh(x * 0.0003125) * 120 * (t2 * t2 * (3 - 2 * t2));
  h += 14 * Math.sin(x * 0.0017 + d * 0.0009) + 9 * Math.sin(x * 0.0043 - d * 0.0021 + 1.3);
  if (d > 5600) { const over = d - 5600; h -= over * over * 0.00009; }
  return GROUND0 + h;
}

// GLSL noise shared by terrain + grass so patches line up exactly
export const NOISE_GLSL = /* glsl */`
float kz_hash12(vec2 p){ vec3 p3 = fract(vec3(p.xyx) * .1031); p3 += dot(p3, p3.yzx + 33.33); return fract((p3.x + p3.y) * p3.z); }
float kz_noise(vec2 p){ vec2 i = floor(p), f = fract(p); vec2 u = f*f*(3.0-2.0*f);
  return mix(mix(kz_hash12(i), kz_hash12(i+vec2(1,0)), u.x), mix(kz_hash12(i+vec2(0,1)), kz_hash12(i+vec2(1,1)), u.x), u.y); }
float kz_fbm(vec2 p){ float a = 0.5, s = 0.0; for(int i=0;i<5;i++){ s += a*kz_noise(p); p = p*2.03 + vec2(17.1, 9.2); a *= 0.5; } return s; }
uniform vec3 uG1; uniform vec3 uG2; uniform vec3 uG3; uniform vec3 uG4;
vec3 kz_grass(vec2 p){
  float n1 = kz_fbm(p*0.00105 + vec2(3.7, 1.1));
  float n2 = kz_fbm(p*0.0039 + vec2(7.3, 2.9));
  float n4 = kz_fbm(p*0.0021 + vec2(3.1, 8.4));
  vec3 c = mix(uG1, uG2, smoothstep(0.28, 0.60, n1));
  c = mix(c, uG3, smoothstep(0.52, 0.80, n2) * 0.65);
  c = mix(c, uG4, smoothstep(0.60, 0.86, n4) * 0.42);
  c *= mix(0.80, 1.06, smoothstep(0.25, 0.7, n2));
  return c;
}
`;

export function grassUniforms() {
  return {
    uG1: { value: new THREE.Color('#25681a') },
    uG2: { value: new THREE.Color('#4a9f22') },
    uG3: { value: new THREE.Color('#6fc032') },
    uG4: { value: new THREE.Color('#a8c93e') },
    uTime: { value: 0 },
    uMouseW: { value: new THREE.Vector2(0, 0) },
    uMouseStrength: { value: 0 },
    uGrassTex: { value: null },
  };
}

// ------------------------------------------------------------------ interactive grass picture textures (cached, seamless, zero network)
let _grassPicTex = null;
export function grassPictureTexture() {
  if (_grassPicTex) return _grassPicTex;
  const S = 512;
  const cv = document.createElement('canvas');
  cv.width = cv.height = S;
  const ctx = cv.getContext('2d');
  // Dark turf soil base (neutral luminance so uG1..uG4 Day/Sunset/Night tint it faithfully)
  ctx.fillStyle = '#40453c';
  ctx.fillRect(0, 0, S, S);
  const rng = mulberry32(2026);
  const drawBlade = (bx, by, len, w, bend, ang, shade, tipB, tint) => {
    const ca = Math.cos(ang), sa = Math.sin(ang);
    const tx = bx + ca * len + (-sa) * bend;
    const ty = by + sa * len + ca * bend;
    const mx = bx + ca * (len * 0.52) + (-sa) * (bend * 0.35);
    const my = by + sa * (len * 0.52) + ca * (bend * 0.35);
    const px = -sa * w, py = ca * w;
    const g = ctx.createLinearGradient(bx, by, tx, ty);
    const r0 = Math.round(62 * shade), g0 = Math.round(66 * shade), b0 = Math.round(58 * shade);
    const r1 = Math.min(255, Math.round((198 + tint * 24) * tipB));
    const g1 = Math.min(255, Math.round(206 * tipB));
    const b1 = Math.min(255, Math.round((176 - tint * 18) * tipB));
    g.addColorStop(0, `rgb(${r0},${g0},${b0})`);
    g.addColorStop(0.55, `rgb(${Math.round((r0 + r1) * 0.54)},${Math.round((g0 + g1) * 0.56)},${Math.round((b0 + b1) * 0.50)})`);
    g.addColorStop(1, `rgb(${r1},${g1},${b1})`);
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.moveTo(bx - px, by - py);
    ctx.quadraticCurveTo(mx - px * 0.55, my - py * 0.55, tx, ty);
    ctx.quadraticCurveTo(mx + px * 0.55, my + py * 0.55, bx + px, by + py);
    ctx.closePath();
    ctx.fill();
  };
  // Soft organic turf clumps for depth between blades
  for (let i = 0; i < 420; i++) {
    const x = rng() * S, y = rng() * S, r = 10 + rng() * 26;
    const lum = Math.round(78 + rng() * 68);
    ctx.fillStyle = `rgba(${lum},${lum + 4},${lum - 6},0.22)`;
    for (const ox of [-S, 0, S]) for (const oy of [-S, 0, S]) {
      if (x + ox + r < 0 || x + ox - r > S || y + oy + r < 0 || y + oy - r > S) continue;
      ctx.beginPath(); ctx.arc(x + ox, y + oy, r, 0, Math.PI * 2); ctx.fill();
    }
  }
  // 4,600 crisp layered curved grass blades wrapped seamlessly on all edges
  for (let i = 0; i < 4600; i++) {
    const x = rng() * S, y = rng() * S;
    const len = 18 + rng() * 34 + (rng() < 0.10 ? 18 : 0);
    const w = 1.6 + rng() * 2.1;
    const ang = -Math.PI * 0.5 + (rng() - 0.5) * 2.3;
    const bend = (rng() - 0.5) * len * 0.55;
    const shade = 0.65 + rng() * 0.55;
    const tipB = 0.72 + (i / 4600) * 0.42 + (rng() - 0.5) * 0.18;
    const tint = (rng() - 0.5) * 0.9;
    const pad = len + 8;
    for (const ox of [-S, 0, S]) {
      if (x + ox < -pad || x + ox > S + pad) continue;
      for (const oy of [-S, 0, S]) {
        if (y + oy < -pad || y + oy > S + pad) continue;
        drawBlade(x + ox, y + oy, len, w, bend, ang, shade, tipB, tint);
      }
    }
  }
  const tex = new THREE.CanvasTexture(cv);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
  tex.anisotropy = 4;
  tex.generateMipmaps = true;
  tex.needsUpdate = true;
  _grassPicTex = tex;
  return tex;
}

let _ridgeTex = null;
function grassRidgeTexture() {
  if (_ridgeTex) return _ridgeTex;
  const W = 1024, H = 160;
  const cv = document.createElement('canvas');
  cv.width = W; cv.height = H;
  const ctx = cv.getContext('2d');
  ctx.clearRect(0, 0, W, H);
  const rng = mulberry32(404);
  for (let i = 0; i < 1200; i++) {
    const x = rng() * W;
    const len = 36 + rng() * 96 + (rng() < 0.08 ? 24 : 0);
    const w = 1.8 + rng() * 2.6;
    const lean = (rng() - 0.5) * 34;
    const lum = 0.68 + rng() * 0.42;
    const r0 = Math.round(70 * lum), g0 = Math.round(76 * lum), b0 = Math.round(62 * lum);
    const r1 = Math.min(255, Math.round(215 * lum)), g1 = Math.min(255, Math.round(224 * lum)), b1 = Math.min(255, Math.round(190 * lum));
    const draw = (ox) => {
      const bx = x + ox, by = H + 2;
      const g = ctx.createLinearGradient(bx, by, bx + lean, by - len);
      g.addColorStop(0, `rgb(${r0},${g0},${b0})`);
      g.addColorStop(1, `rgb(${r1},${g1},${b1})`);
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.moveTo(bx - w, by);
      ctx.quadraticCurveTo(bx + lean * 0.35 - w * 0.5, by - len * 0.55, bx + lean, by - len);
      ctx.quadraticCurveTo(bx + lean * 0.35 + w * 0.5, by - len * 0.55, bx + w, by);
      ctx.closePath();
      ctx.fill();
    };
    draw(0);
    if (x < 40) draw(W);
    if (x > W - 40) draw(-W);
  }
  const tex = new THREE.CanvasTexture(cv);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.wrapS = THREE.RepeatWrapping;
  tex.wrapT = THREE.ClampToEdgeWrapping;
  tex.needsUpdate = true;
  _ridgeTex = tex;
  return tex;
}

// ------------------------------------------------------------------ sky dome
export function makeSky(exposure) {
  const mat = new THREE.ShaderMaterial({
    side: THREE.BackSide, depthWrite: false, fog: false,
    uniforms: {
      uTop: { value: preTone('#1d5ccf', exposure) },
      uMid: { value: preTone('#3f86e6', exposure) },
      uLow: { value: preTone('#86b8ef', exposure) },
      uHor: { value: preTone('#cfe3f6', exposure) },
      uGround: { value: preTone('#6f9a55', exposure) },
      uSun: { value: new THREE.Vector3(-0.55, 0.55, 0.62).normalize() },
    },
    vertexShader: /* glsl */`
      varying vec3 vDir;
      void main(){ vDir = normalize((modelMatrix * vec4(position,1.0)).xyz - cameraPosition);
        vec4 p = projectionMatrix * viewMatrix * modelMatrix * vec4(position,1.0); gl_Position = p.xyww; }`,
    fragmentShader: /* glsl */`
      uniform vec3 uTop, uMid, uLow, uHor, uGround, uSun; varying vec3 vDir;
      void main(){
        vec3 d = normalize(vDir); float e = d.y;
        vec3 c = mix(uHor, uLow, smoothstep(0.0, 0.035, e));
        c = mix(c, uMid, smoothstep(0.03, 0.13, e));
        c = mix(c, uTop, smoothstep(0.12, 0.36, e));
        float s = max(0.0, dot(d, uSun));
        c *= 1.0 + 0.10 * pow(s, 6.0);
        if (e < 0.0) c = mix(uHor, uGround, smoothstep(0.0, -0.08, e));
        gl_FragColor = vec4(c, 1.0);
      }`,
  });
  const sky = new THREE.Mesh(new THREE.SphereGeometry(60000, 48, 24), mat);
  sky.renderOrder = -10;
  sky.frustumCulled = false;
  return sky;
}

// Env scene for PMREM (sky above, grass below) so plastic picks up a believable outdoor reflection
export function makeEnvScene() {
  const s = new THREE.Scene();
  const mat = new THREE.ShaderMaterial({
    side: THREE.BackSide,
    vertexShader: `varying vec3 vP; void main(){ vP = position; gl_Position = projectionMatrix*modelViewMatrix*vec4(position,1.0);} `,
    fragmentShader: `varying vec3 vP; void main(){ vec3 d = normalize(vP); float e = d.y;
      vec3 sky = mix(vec3(0.62,0.78,1.0)*1.25, vec3(0.10,0.28,0.85), smoothstep(0.0,0.7,e));
      vec3 gr = mix(vec3(0.30,0.45,0.18), vec3(0.06,0.20,0.03), smoothstep(0.0,-0.4,e));
      vec3 c = e > 0.0 ? sky : gr;
      float sun = pow(max(0.0, dot(d, normalize(vec3(-0.5,0.62,0.6)))), 64.0);
      c += vec3(1.2,1.1,0.95)*sun;
      gl_FragColor = vec4(c,1.0);} `,
  });
  s.add(new THREE.Mesh(new THREE.SphereGeometry(100, 32, 16), mat));
  return s;
}

// ------------------------------------------------------------------ clouds: puff-sphere impostors with fbm erosion
const CLOUD_VS = /* glsl */`varying vec2 vUv; void main(){ vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position,1.0); }`;
const CLOUD_FS = /* glsl */`
  varying vec2 vUv;
  uniform vec3 uPuffs[48]; uniform int uCount; uniform float uAspect, uSeed, uBase, uOpacity, uHaze, uTime, uSoft, uStretch;
  uniform vec3 uSun, uLit, uShade, uHazeCol;
  float h12(vec2 p){ vec3 p3 = fract(vec3(p.xyx) * .1031); p3 += dot(p3, p3.yzx + 33.33); return fract((p3.x + p3.y) * p3.z); }
  float vn(vec2 p){ vec2 i=floor(p), f=fract(p); vec2 u=f*f*(3.0-2.0*f);
    return mix(mix(h12(i),h12(i+vec2(1,0)),u.x), mix(h12(i+vec2(0,1)),h12(i+vec2(1,1)),u.x), u.y); }
  float fbm(vec2 p){ float a=0.5,s=0.0; for(int i=0;i<5;i++){ s+=a*vn(p); p=p*2.07+vec2(5.3,1.7); a*=0.5;} return s; }
  // union of puff spheres; coverage + a blended (soft-crease) surface normal
  float puffs(vec2 q, out vec3 n){
    float cov = 0.0; vec3 acc = vec3(0.0); float wsum = 0.0;
    for (int i = 0; i < 48; i++) {
      if (i >= uCount) break;
      vec3 c = uPuffs[i]; vec2 d = q - c.xy; float k = 1.0 - dot(d,d)/(c.z*c.z);
      if (k > 0.0) {
        float h = c.z * sqrt(k);
        float wgt = pow(h, 6.0) + 1e-6;
        acc += vec3(d / c.z, sqrt(k)) * wgt; wsum += wgt;
        cov = max(cov, k);
      }
    }
    n = wsum > 0.0 ? normalize(acc / wsum) : vec3(0.0, 0.0, 1.0);
    return cov;
  }
  float dens(vec2 q, vec2 sp, out vec3 n){
    float base = smoothstep(uBase - 0.02, uBase + 0.22, q.y);
    float det = fbm(sp * 4.0);
    float det2 = fbm(sp * 9.0 + 3.0);
    float c = puffs(vec2(q.x / uStretch, q.y), n) * base;
    return c * (0.50 + 0.95 * det) - 0.09 + (det2 - 0.5) * 0.22 * c;
  }
  float billow(vec2 p){ return abs(vn(p) * 2.0 - 1.0); }
  void main(){
    vec2 p = (vUv*2.0-1.0) * vec2(uAspect, 1.0);
    vec2 sp = p + vec2(uSeed*13.1, uSeed*7.7);
    vec2 w = vec2(fbm(sp*1.7), fbm(sp*1.7 + 9.2)) - 0.5;
    vec2 q = p + w * 0.22;
    vec3 n;
    float d0 = dens(q, sp, n);
    float a = smoothstep(-0.02 - 0.04 * uSoft, 0.62 + 0.3 * uSoft, d0);
    vec2 e = abs(vUv * 2.0 - 1.0);
    a *= smoothstep(1.0, 0.86, e.x) * smoothstep(1.0, 0.80, e.y);
    if (a < 0.002) discard;
    // self-shadow: how much cloud lies toward the sun (screen-space march, 3 taps)
    vec2 s2 = normalize(uSun.xy);
    vec3 nd;
    float occ = 0.0;
    occ += max(0.0, dens(q + s2 * 0.07, sp + s2 * 0.07, nd));
    occ += max(0.0, dens(q + s2 * 0.16, sp + s2 * 0.16, nd)) * 0.8;
    occ += max(0.0, dens(q + s2 * 0.30, sp + s2 * 0.30, nd)) * 0.6;
    float self = exp(-occ * 1.15);
    vec2 bp = sp * 6.0; float e0 = 0.02;
    float b0 = billow(bp) + 0.5 * billow(bp * 2.3);
    vec2 bg = vec2(billow(bp + vec2(e0, 0.0)) + 0.5 * billow((bp + vec2(e0, 0.0)) * 2.3) - b0,
                   billow(bp + vec2(0.0, e0)) + 0.5 * billow((bp + vec2(0.0, e0)) * 2.3) - b0) / e0;
    vec3 nn = normalize(n + vec3(-bg * 0.035, 0.0));
    float lam = clamp(dot(nn, uSun) * 0.5 + 0.5, 0.0, 1.0);
    float light = clamp(lam * 0.78 + self * 0.42 - 0.12 - (1.0 - b0) * 0.07, 0.0, 1.0);
    float under = smoothstep(uBase - 0.05, uBase + 0.85, q.y);           // flat, greyer underside
    vec3 col = mix(uShade, uLit, light);
    col *= mix(0.84, 1.0, under);
    // silver lining where it thins out on the sun side
    col += uLit * 0.12 * (1.0 - smoothstep(0.02, 0.25, d0)) * lam;
    col = mix(col, uHazeCol, uHaze);
    gl_FragColor = vec4(col, a * uOpacity);
  }`;

export function makeCloud({ seed, aspect: quadAspect = 2.2, puffs = 14, haze = 0, opacity = 1, exposure = 1, tower = 0.5, lobes = true, soft = 0, stretch = 1 }) {
  const rng = mulberry32(seed * 9973 + 17);
  const aspect = quadAspect / stretch; // puffs live in x-compressed space
  const base = -0.66;
  const P = [];
  const span = aspect * 0.80;
  const nb = Math.max(Math.round(puffs * 0.40), Math.ceil(span * 2 / 0.40));
  for (let i = 0; i < nb; i++) {
    const t = (i + 0.5) / nb * 2 - 1;
    const r = 0.17 + rng() * 0.12 + (1 - Math.abs(t)) * 0.10;
    P.push(new THREE.Vector3(t * span + (rng() - 0.5) * 0.14, base + r * 0.55, r));
  }
  const peak = (rng() - 0.5) * aspect * 0.5;
  for (let i = 0; i < puffs - Math.round(puffs * 0.40); i++) {
    const t = (rng() * 2 - 1);
    const x = peak * (1 - Math.abs(t)) + t * aspect * 0.62;
    const dome = Math.max(0, 1 - Math.pow((x - peak) / (aspect * 0.78), 2));
    const r = 0.14 + (0.22 + 0.22 * tower) * dome * (0.55 + 0.45 * rng());
    const y = base + 0.12 + dome * (0.20 + (0.30 + 0.25 * tower) * rng());
    P.push(new THREE.Vector3(x, Math.min(y, 0.96 - r), r));
  }
  // cauliflower: smaller lobes riding on the upper surface of the big puffs
  const main = P.slice();
  main.sort((a, b) => b.z - a.z);
  for (const m of (lobes ? main : [])) {
    if (P.length >= 46) break;
    const nsub = m.z > 0.3 ? 3 : 2;
    for (let j = 0; j < nsub && P.length < 46; j++) {
      const ang = Math.PI * (0.15 + 0.7 * ((j + rng() * 0.8) / nsub));
      const rr = m.z * (0.34 + rng() * 0.16);
      const dist = m.z * (0.78 + rng() * 0.12);
      const x = m.x + Math.cos(ang) * dist, y = m.y + Math.sin(ang) * dist;
      if (Math.abs(x) + rr < aspect * 0.95 && y + rr < 0.95) P.push(new THREE.Vector3(x, y, rr));
    }
  }
  const count = P.length;
  while (P.length < 48) P.push(new THREE.Vector3(0, 0, 0.0001));
  const mat = new THREE.ShaderMaterial({
    transparent: true, depthWrite: false, fog: false,
    uniforms: {
      uPuffs: { value: P }, uCount: { value: count }, uAspect: { value: quadAspect }, uSeed: { value: seed * 0.37 },
      uBase: { value: base }, uOpacity: { value: opacity }, uHaze: { value: haze }, uTime: { value: 0 }, uSoft: { value: soft }, uStretch: { value: stretch },
      uSun: { value: new THREE.Vector3(-0.45, 0.62, 0.65).normalize() },
      uLit: { value: preTone('#f6f8fb', exposure) },
      uShade: { value: preTone('#8499bd', exposure) },
      uHazeCol: { value: preTone('#d6e6f6', exposure) },
    },
    vertexShader: CLOUD_VS, fragmentShader: CLOUD_FS,
  });
  const m = new THREE.Mesh(new THREE.PlaneGeometry(2 * quadAspect, 2), mat);
  m.frustumCulled = false;
  return m;
}

// ------------------------------------------------------------------ terrain
export function makeTerrain(uniforms, opts = {}) {
  const NX = opts.nx || 220, NZ = opts.nz || 156;
  const xs = 30000, z0 = 1500, zspan = 17000;
  const row = NX + 1;
  const pos = new Float32Array(row * (NZ + 1) * 3);
  const zVals = new Float32Array(NZ + 1);
  for (let j = 0; j <= NZ; j++) zVals[j] = z0 - zspan * Math.pow(j / NZ, 1.9);
  const xVals = new Float32Array(row);
  for (let i = 0; i <= NX; i++) {
    const v = i / NX * 2 - 1;
    xVals[i] = Math.sign(v) * Math.pow(Math.abs(v), 1.6) * xs * 0.5;
  }
  let k = 0;
  for (let j = 0; j <= NZ; j++) {
    const z = zVals[j];
    for (let i = 0; i <= NX; i++) {
      const x = xVals[i];
      pos[k++] = x; pos[k++] = groundY(x, z); pos[k++] = z;
    }
  }
  const idx = new Uint32Array(NX * NZ * 6);
  let p = 0;
  for (let j = 0; j < NZ; j++) {
    const jrow = j * row;
    for (let i = 0; i < NX; i++) {
      const a = jrow + i, b = a + 1, c = a + row, d = c + 1;
      // Counter-clockwise when viewed from +Y (since z decreases as j increases), so normals point UP (+Y)!
      idx[p++] = a; idx[p++] = b; idx[p++] = c;
      idx[p++] = b; idx[p++] = d; idx[p++] = c;
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(pos, 3));
  g.setIndex(new THREE.BufferAttribute(idx, 1));
  g.computeVertexNormals();
  const mat = new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.92, metalness: 0 });
  if (!uniforms.uGrassTex.value) uniforms.uGrassTex.value = grassPictureTexture();
  mat.onBeforeCompile = (sh) => {
    Object.assign(sh.uniforms, uniforms);
    sh.vertexShader = sh.vertexShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vKzW;')
      .replace('#include <fog_vertex>', '#include <fog_vertex>\nvKzW = (modelMatrix * vec4(transformed,1.0)).xyz;');
    sh.fragmentShader = sh.fragmentShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vKzW;\nuniform sampler2D uGrassTex;\nuniform float uTime, uMouseStrength;\nuniform vec2 uMouseW;\n' + NOISE_GLSL)
      .replace('#include <color_fragment>', `
        #include <color_fragment>
        {
          vec2 wp = vKzW.xz;
          float dist = length(vKzW - cameraPosition);
          // Interactive breeze wave + bounded cursor parting/ripple over the grass picture (zero NaN/overflow)
          vec2 wind = vec2(
            sin(uTime * 1.45 + wp.x * 0.0038 + wp.y * 0.0029),
            cos(uTime * 1.15 + wp.y * 0.0044 - wp.x * 0.0021)
          ) * 6.5;
          float push = 0.0;
          vec2 uvOff = wind;
          if (uMouseStrength > 0.002) {
            vec2 md = wp - uMouseW;
            if (abs(md.x) < 900.0 && abs(md.y) < 900.0) {
              float mr = length(md);
              if (mr < 900.0) {
                float k = mr / 360.0;
                push = exp(-k * k) * uMouseStrength;
                vec2 mdir = mr > 1.0 ? md / mr : vec2(0.0, 1.0);
                float ripple = sin(mr * 0.032 - uTime * 7.0) * 0.35 + 1.0;
                uvOff += mdir * push * 58.0 * ripple;
              }
            }
          }

          // Multi-scale rotated picture sampling eliminates visible tiling near and far
          vec2 uv1 = (wp + uvOff) * 0.0062;
          vec2 p2 = mat2(0.80, -0.60, 0.60, 0.80) * (wp + uvOff * 0.65);
          vec2 uv2 = p2 * 0.0022 + vec2(0.37, 0.71);
          vec3 t1 = texture2D(uGrassTex, uv1).rgb;
          vec3 t2 = texture2D(uGrassTex, uv2).rgb;
          float bladeLum = mix(dot(t2, vec3(0.33, 0.44, 0.23)), dot(t1, vec3(0.33, 0.44, 0.23)), clamp(1.0 - dist / 4600.0, 0.30, 0.90));

          // Tint the grass picture with the exact Daylight / Sunset / Night palette (uG1..uG4)
          vec3 baseGrass = kz_grass(wp);
          vec3 gc = baseGrass * mix(0.62, 1.65, clamp(bladeLum, 0.0, 1.0));
          gc *= 1.0 + push * 0.20;
          gc = mix(baseGrass * 0.96, gc, clamp(1.15 - dist / 6800.0, 0.35, 1.0));
          diffuseColor.rgb = max(gc, baseGrass * 0.30);
        }`);
  };
  const mesh = new THREE.Mesh(g, mat);
  mesh.receiveShadow = true;
  return mesh;
}

// Interactive picture-based grass crest ribbon (1 draw call, crisp spiky horizon blades that sway & bend for the cursor)
export function makeGrassPicture({ camZ, uniforms }) {
  const group = new THREE.Group();
  const segs = 120;
  const width = 12000;
  const hBlade = 68;
  // Single distant crest ribbon so there are zero mid-hill stripes, lit identically to the terrain by uLightTint
  const zBands = [camZ - 4900];
  const mat = new THREE.ShaderMaterial({
    transparent: true, depthWrite: false, side: THREE.DoubleSide,
    uniforms: {
      uRidge: { value: grassRidgeTexture() },
      uG1: uniforms.uG1, uG2: uniforms.uG2, uG3: uniforms.uG3, uG4: uniforms.uG4,
      uTime: uniforms.uTime, uMouseW: uniforms.uMouseW, uMouseStrength: uniforms.uMouseStrength,
      uLightTint: { value: new THREE.Color(1, 1, 1) },
      uFogColor: { value: new THREE.Color('#bcd6ef') },
      uFogNear: { value: 5200 }, uFogFar: { value: 52000 },
    },
    vertexShader: /* glsl */`
      uniform float uTime, uMouseStrength; uniform vec2 uMouseW;
      varying vec2 vUv; varying vec3 vW;
      void main() {
        vUv = uv;
        vec3 p = position;
        vec4 wp = modelMatrix * vec4(p, 1.0);
        float tip = uv.y;
        float sway = sin(uTime * 1.65 + wp.x * 0.0045 + wp.z * 0.003) * 14.0
                   + sin(uTime * 2.8 + wp.x * 0.011) * 5.0;
        float push = 0.0;
        float pushX = 0.0;
        if (uMouseStrength > 0.002) {
          vec2 md = wp.xz - uMouseW;
          if (abs(md.x) < 900.0 && abs(md.y) < 900.0) {
            float mr = length(md);
            if (mr < 900.0) {
              float k = mr / 340.0;
              push = exp(-k * k) * uMouseStrength;
              pushX = (mr > 1.0 ? md.x / mr : 0.0) * push * 48.0;
            }
          }
        }
        p.x += (sway + pushX) * tip * tip;
        p.y -= push * 14.0 * tip * tip;
        vW = (modelMatrix * vec4(p, 1.0)).xyz;
        gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0);
      }`,
    fragmentShader: /* glsl */`
      uniform sampler2D uRidge;
      uniform vec3 uG1, uG2, uG3, uG4, uFogColor, uLightTint;
      uniform float uFogNear, uFogFar;
      varying vec2 vUv; varying vec3 vW;
      void main() {
        vec4 tex = texture2D(uRidge, vec2(vUv.x * 11.0, vUv.y));
        if (tex.a < 0.25) discard;
        float lum = dot(tex.rgb, vec3(0.3, 0.45, 0.25));
        vec3 base = mix(uG1, uG2, 0.55);
        vec3 tip = mix(uG3, uG4, 0.40);
        vec3 col = mix(base, tip, smoothstep(0.1, 0.92, vUv.y)) * mix(0.75, 1.25, lum) * uLightTint;
        float fogD = length(vW - cameraPosition);
        float fogF = smoothstep(uFogNear, uFogFar, fogD);
        col = mix(col, uFogColor, fogF);
        float fadeBase = smoothstep(0.0, 0.28, vUv.y);
        gl_FragColor = vec4(col, tex.a * 0.90 * fadeBase);
      }`,
  });
  for (let b = 0; b < zBands.length; b++) {
    const z = zBands[b];
    const scaleH = 1 + b * 0.45;
    const pos = new Float32Array((segs + 1) * 2 * 3);
    const uv = new Float32Array((segs + 1) * 2 * 2);
    const idx = new Uint16Array(segs * 6);
    for (let i = 0; i <= segs; i++) {
      const t = i / segs;
      const x = (t - 0.5) * width;
      const y = groundY(x, z) - 6;
      const vi = i * 6, ui = i * 4;
      pos[vi] = x; pos[vi + 1] = y; pos[vi + 2] = z;
      pos[vi + 3] = x; pos[vi + 4] = y + hBlade * scaleH; pos[vi + 5] = z;
      uv[ui] = t + b * 0.23; uv[ui + 1] = 0;
      uv[ui + 2] = t + b * 0.23; uv[ui + 3] = 1;
      if (i < segs) {
        const a = i * 2, ii = i * 6;
        idx[ii] = a; idx[ii + 1] = a + 1; idx[ii + 2] = a + 2;
        idx[ii + 3] = a + 1; idx[ii + 4] = a + 3; idx[ii + 5] = a + 2;
      }
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(pos, 3));
    geo.setAttribute('uv', new THREE.BufferAttribute(uv, 2));
    geo.setIndex(new THREE.BufferAttribute(idx, 1));
    const strip = new THREE.Mesh(geo, mat);
    strip.renderOrder = 1;
    group.add(strip);
  }
  group.count = 0;
  group.userData.maxCount = 0;
  group.userData.mode = 'picture';
  group.userData.mat = mat;
  group.userData.cancelBuild = () => {};
  return group;
}

// ------------------------------------------------------------------ grass blades (cached geometry + progressive zero-alloc fill)
let _bladeGeo = null;
function bladeGeometry() {
  if (_bladeGeo) return _bladeGeo;
  // 3 quads + tip triangle, unit height, unit base width, gentle forward curve
  const rows = [0, 0.33, 0.62, 0.84];
  const pos = [], col = [], nrm = [], idx = [];
  const n = new THREE.Vector3(0, 1, 0.28).normalize();
  rows.forEach((t) => {
    const w = 0.5 * Math.pow(1 - t, 0.85);
    const z = 0.32 * t * t;
    pos.push(-w, t, z, w, t, z);
    const c = t < 0.01 ? [0.34, 0.38, 0.33] : [0.45 + 0.62 * t, 0.48 + 0.60 * t, 0.40 + 0.42 * t];
    col.push(...c, ...c);
    nrm.push(n.x, n.y, n.z, n.x, n.y, n.z);
  });
  pos.push(0.02, 1.0, 0.32); col.push(1.12, 1.10, 0.86); nrm.push(n.x, n.y, n.z);
  for (let r = 0; r < 3; r++) { const a = r * 2; idx.push(a, a + 1, a + 2, a + 1, a + 3, a + 2); }
  idx.push(6, 7, 8);
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute('normal', new THREE.Float32BufferAttribute(nrm, 3));
  g.setAttribute('color', new THREE.Float32BufferAttribute(col, 3));
  g.setIndex(idx);
  _bladeGeo = g;
  return g;
}

// Inline Euler (XYZ) -> Quaternion -> TRS 4x4 column-major matrix directly into Float32Array (zero allocations per blade)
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
  mats[o]     = (1 - (yy + zz)) * sx;
  mats[o + 1] = (xy + wz) * sx;
  mats[o + 2] = (xz - wy) * sx;
  mats[o + 3] = 0;
  mats[o + 4] = (xy - wz) * sy;
  mats[o + 5] = (1 - (xx + zz)) * sy;
  mats[o + 6] = (yz + wx) * sy;
  mats[o + 7] = 0;
  mats[o + 8] = (xz + wy) * sz;
  mats[o + 9] = (yz - wx) * sz;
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

export function makeGrass({ count, camZ, uniforms, seed = 7, halfFov = 0.75, progressive = false, useWorker = true, initialCount = 0, onChunk = null }) {
  const geo = bladeGeometry();
  const mat = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.58, metalness: 0, side: THREE.DoubleSide });
  mat.onBeforeCompile = (sh) => {
    Object.assign(sh.uniforms, uniforms);
    sh.vertexShader = sh.vertexShader
      .replace('#include <common>', '#include <common>\n' + NOISE_GLSL + '\nuniform float uTime;')
      .replace('#include <begin_vertex>', `
        #include <begin_vertex>
        float kzT = position.y;
        float kzW = sin(uTime * 1.6 + kzI.x * 0.0042 + kzI.z * 0.0031) * 0.6 + sin(uTime * 2.7 + kzI.x * 0.013) * 0.25;
        transformed.z += kzT * kzT * 0.22 * kzW;
        transformed.x += kzT * kzT * 0.10 * kzW;`)
      .replace('#include <shadowmap_vertex>', `
        vec4 kzWP = worldPosition;
        worldPosition = mix(worldPosition, modelMatrix * instanceMatrix * vec4(0.0, 0.25, 0.0, 1.0), 0.88);
        #include <shadowmap_vertex>
        worldPosition = kzWP;`)
      .replace('#include <color_vertex>', `
        #include <color_vertex>
        vec3 kzI = vec3(instanceMatrix[3][0], instanceMatrix[3][1], instanceMatrix[3][2]);
        vColor.rgb *= kz_grass(kzI.xz);`);
    // keep the "up" normal on both faces (no flip) so blades shade like turf
    sh.fragmentShader = sh.fragmentShader.replace('#include <normal_fragment_begin>',
      THREE.ShaderChunk.normal_fragment_begin.replace('gl_FrontFacing ? 1.0 : - 1.0', '1.0'));
  };
  const mesh = new THREE.InstancedMesh(geo, mat, count);
  // Ensure instanceColor buffer exists before direct typed-array writes
  if (!mesh.instanceColor) mesh.instanceColor = new THREE.InstancedBufferAttribute(new Float32Array(count * 3), 3);
  const mats = mesh.instanceMatrix.array;
  const cols = mesh.instanceColor.array;
  let built = 0, cancelled = false, timer = 0, worker = null;

  function applyChunk(start, n, cMats, cCols) {
    if (cancelled || start >= count) return;
    const fit = Math.min(n, count - start);
    mats.set(fit === n ? cMats : cMats.subarray(0, fit * 16), start * 16);
    cols.set(fit === n ? cCols : cCols.subarray(0, fit * 3), start * 3);
    if (start + fit > built) built = start + fit;
    mesh.count = built;
    if (typeof mesh.instanceMatrix.addUpdateRange === 'function') {
      mesh.instanceMatrix.addUpdateRange(start * 16, fit * 16);
      mesh.instanceColor.addUpdateRange(start * 3, fit * 3);
    }
    mesh.instanceMatrix.needsUpdate = true;
    mesh.instanceColor.needsUpdate = true;
    if (onChunk) onChunk(built, count);
  }

  function runMainThread() {
    const rng = mulberry32(seed);
    const invMin = 1 / 430, invMax = 1 / 7400, invSpan = invMin - invMax;
    const TAU = Math.PI * 2;
    function fillRange(start, end) {
      const stop = Math.min(end, count);
      for (let i = start; i < stop; i++) {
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
      built = stop;
      mesh.count = built;
      mesh.instanceMatrix.needsUpdate = true;
      mesh.instanceColor.needsUpdate = true;
    }
    const firstBatch = progressive ? Math.min(count, initialCount) : count;
    if (firstBatch > 0) fillRange(0, firstBatch);
    else mesh.count = 0;
    function pump() {
      timer = 0;
      if (cancelled || built >= count) return;
      const t0 = performance.now();
      while (built < count && performance.now() - t0 < 10) fillRange(built, built + 3000);
      if (onChunk) onChunk(built, count);
      if (built < count) timer = setTimeout(pump, 16);
    }
    if (progressive && built < count) timer = setTimeout(pump, 24);
  }

  // Prefer off-main-thread Web Worker with zero-copy transferable Float32Arrays
  if (progressive && useWorker && typeof Worker !== 'undefined') {
    mesh.count = 0;
    try {
      worker = new Worker(new URL('./world.worker.js', import.meta.url));
      worker.onmessage = (ev) => {
        const d = ev.data;
        if (!d || cancelled) return;
        if (d.kind === 'chunk') applyChunk(d.start, d.n, d.mats, d.cols);
        else if (d.kind === 'done' && worker) { worker.terminate(); worker = null; }
      };
      worker.onerror = () => {
        if (worker) { worker.terminate(); worker = null; }
        if (!cancelled && built < count) runMainThread();
      };
      worker.postMessage({ kind: 'grass', count, camZ, seed, halfFov, chunkSize: Math.min(8000, Math.max(2500, Math.ceil(count / 6))) });
    } catch (_) {
      worker = null;
      runMainThread();
    }
  } else {
    runMainThread();
  }

  mesh.userData.maxCount = count;
  mesh.userData.cancelBuild = () => {
    cancelled = true;
    if (timer) { clearTimeout(timer); timer = 0; }
    if (worker) { try { worker.terminate(); } catch (_) {} worker = null; }
  };
  mesh.receiveShadow = true;
  mesh.castShadow = false;
  mesh.frustumCulled = false;
  return mesh;
}
