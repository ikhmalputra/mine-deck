// The map and 3-D scenes of the Discovery and Exploration screens. This file draws
// and nothing else: every figure it shows comes from the server's JSON.
(function () {
  'use strict';
  const root = document.querySelector('.space');
  if (!root) return;
  const $ = (s) => document.querySelector(s);
  const cv = $('#gl'), pinsEl = $('#pins'), tip = $('#tip');
  const gl = cv.getContext('webgl2', { antialias: true });
  if (!gl) {
    cv.insertAdjacentHTML('afterend', '<p class="nogl">This browser cannot draw 3-D. The answer, the tools and the tables below still work.</p>');
    return;
  }

  // ---------- GL ----------
  const shader = (type, src) => {
    const o = gl.createShader(type);
    gl.shaderSource(o, src); gl.compileShader(o);
    if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(o));
    return o;
  };
  const prog = gl.createProgram();
  gl.attachShader(prog, shader(gl.VERTEX_SHADER, `#version 300 es
in vec3 p,n,c;in float q;uniform mat4 M;out vec3 vn,vc,vp;out float vq;
void main(){gl_Position=M*vec4(p,1.);vp=p;vn=n;vc=c;vq=q;}`));
  gl.attachShader(prog, shader(gl.FRAGMENT_SHADER, `#version 300 es
precision highp float;in vec3 vn,vc,vp;in float vq;uniform float a,best,flatc,glass;uniform vec3 eye;uniform vec4 cut;out vec4 o;
void main(){if(cut.w>0.&&abs(dot(vp.xy,cut.xy)-cut.z)>cut.w)discard;vec3 N=normalize(vn);if(!gl_FrontFacing)N=-N;
float sun=max(dot(N,normalize(vec3(-.45,-.35,.82))),0.),sky=.5+.5*N.z;
vec3 c=vc*mix(.74+.34*sun+.08*sky,1.,flatc);float al=a;
if(vq>=0.&&vq>best){float g=dot(c,vec3(.3,.6,.1));c=mix(vec3(g),vec3(.9,.92,.95),.7);}
if(glass>0.){float f=pow(1.-abs(dot(N,normalize(eye-vp))),2.);al=clamp(a*(.45+2.6*f),0.,1.);c=vc*(.92+.3*sun)+f*.25;}
o=vec4(min(c,1.)*al,al);}`));
  gl.linkProgram(prog); gl.useProgram(prog);
  const U = {};
  for (const k of ['M', 'a', 'best', 'flatc', 'glass', 'eye', 'cut']) U[k] = gl.getUniformLocation(prog, k);
  const AT = ['p', 'n', 'c', 'q'].map((k) => gl.getAttribLocation(prog, k));

  // A mesh from {p, n, c, q?} arrays. `free` releases it before a rebuild.
  function mesh(T, opts) {
    const vao = gl.createVertexArray(), bufs = [];
    gl.bindVertexArray(vao);
    [[T.p, 3], [T.n, 3], [T.c, 3], [T.q && T.q.length ? T.q : new Float32Array(T.p.length / 3).fill(-1), 1]].forEach(([d, size], k) => {
      const b = gl.createBuffer(); bufs.push(b);
      gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(d), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(AT[k]); gl.vertexAttribPointer(AT[k], size, gl.FLOAT, false, 0, 0);
    });
    return Object.assign({ vao, bufs, count: T.p.length / 3, a: 1, flat: 0, glass: 0, lines: false, on: true }, opts);
  }
  const free = (m) => { if (!m) return; m.bufs.forEach((b) => gl.deleteBuffer(b)); gl.deleteVertexArray(m.vao); };
  const T = () => ({ p: [], n: [], c: [], q: [] });
  const push = (t, p, n, c) => { t.p.push(p[0], p[1], p[2]); t.n.push(n[0], n[1], n[2]); t.c.push(c[0], c[1], c[2]); };

  // ---------- small maths ----------
  const hex = (h) => [1, 3, 5].map((k) => parseInt(h.slice(k, k + 2), 16) / 255);
  const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const scl = (a, s) => [a[0] * s, a[1] * s, a[2] * s];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const norm = (a) => scl(a, 1 / (Math.hypot(a[0], a[1], a[2]) || 1));
  const lerp = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  function ramp(stops, x) {
    if (x <= stops[0][0]) return hex(stops[0][1]);
    for (let k = 1; k < stops.length; k++) {
      if (x <= stops[k][0]) return lerp(hex(stops[k - 1][1]), hex(stops[k][1]), (x - stops[k - 1][0]) / (stops[k][0] - stops[k - 1][0]));
    }
    return hex(stops[stops.length - 1][1]);
  }
  function tube(t, a, b, r, col, seg) {
    seg = seg || 12;
    const d = norm(sub(b, a)), u = norm(cross(d, Math.abs(d[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0])), v = cross(d, u);
    const ring = (k) => { const g = k / seg * Math.PI * 2; return add(scl(u, Math.cos(g)), scl(v, Math.sin(g))); };
    const down = scl(d, -1);
    for (let k = 0; k < seg; k++) {
      const n0 = ring(k), n1 = ring(k + 1), A = add(a, scl(n0, r)), B = add(a, scl(n1, r)), C = add(b, scl(n1, r)), E = add(b, scl(n0, r));
      push(t, A, n0, col); push(t, B, n1, col); push(t, C, n1, col); push(t, A, n0, col); push(t, C, n1, col); push(t, E, n0, col);
      push(t, a, down, col); push(t, B, down, col); push(t, A, down, col); push(t, b, d, col); push(t, E, d, col); push(t, C, d, col);
    }
  }
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));

  // ---------- camera and drawing ----------
  let scene = null, cam = { yaw: 0, pitch: 0.6, dist: 1000, t: [0, 0, 0] }, MVP = null, eye = [0, 0, 0], anim = 0;
  function matrix() {
    const { yaw, pitch, dist, t } = cam, asp = cv.clientWidth / Math.max(cv.clientHeight, 1);
    const f = [-Math.sin(yaw) * Math.cos(pitch), Math.cos(yaw) * Math.cos(pitch), -Math.sin(pitch)];
    eye = sub(t, scl(f, dist));
    const r = norm(cross(f, [0, 0, 1])), u = cross(r, f), n = dist * 0.02, far = dist * 8, k = 1 / Math.tan(0.3);
    const V = [r[0], u[0], -f[0], 0, r[1], u[1], -f[1], 0, r[2], u[2], -f[2], 0, -dot(r, eye), -dot(u, eye), dot(f, eye), 1];
    const P = [k / asp, 0, 0, 0, 0, k, 0, 0, 0, 0, (far + n) / (n - far), -1, 0, 0, 2 * far * n / (n - far), 0];
    const O = new Array(16);
    for (let c = 0; c < 4; c++) for (let row = 0; row < 4; row++) {
      let s = 0;
      for (let q = 0; q < 4; q++) s += P[q * 4 + row] * V[c * 4 + q];
      O[c * 4 + row] = s;
    }
    return O;
  }
  // World point to canvas pixels, or null when behind the camera.
  function project(p) {
    if (!MVP) return null;
    const w = MVP[3] * p[0] + MVP[7] * p[1] + MVP[11] * p[2] + MVP[15];
    if (w <= 0) return null;
    const x = (MVP[0] * p[0] + MVP[4] * p[1] + MVP[8] * p[2] + MVP[12]) / w;
    const y = (MVP[1] * p[0] + MVP[5] * p[1] + MVP[9] * p[2] + MVP[13]) / w;
    return [(x + 1) / 2 * cv.clientWidth, (1 - y) / 2 * cv.clientHeight, w];
  }
  let queued = false;
  function draw() {
    if (queued) return;
    queued = true;
    requestAnimationFrame(render);
  }
  function render() {
    queued = false;
    const d = Math.min(window.devicePixelRatio || 1, 2), w = cv.clientWidth * d | 0, h = cv.clientHeight * d | 0;
    if (cv.width !== w || cv.height !== h) { cv.width = w; cv.height = h; }
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    if (!scene) return;
    gl.enable(gl.DEPTH_TEST); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    MVP = matrix();
    gl.uniformMatrix4fv(U.M, false, MVP);
    gl.uniform3fv(U.eye, eye);
    gl.uniform4fv(U.cut, scene.slab || [0, 0, 0, 0]);
    gl.uniform1f(U.best, scene.best === undefined ? 1 : scene.best);
    // Solid first; see-through after, without writing depth. Meshes marked
    // `over` come last on a fresh depth, so rock cannot hide them.
    const list = scene.meshes().filter((m) => m && m.on);
    const solid = (l) => l.filter((m) => m.a >= 1).concat(l.filter((m) => m.a < 1));
    const order = solid(list.filter((m) => !m.over)).concat(solid(list.filter((m) => m.over)));
    for (const [i, m] of order.entries()) {
      if (m.over && !(order[i - 1] || {}).over) { gl.depthMask(true); gl.clear(gl.DEPTH_BUFFER_BIT); }
      gl.depthMask(m.a >= 1);
      gl.uniform1f(U.a, m.a); gl.uniform1f(U.flatc, m.flat); gl.uniform1f(U.glass, m.glass);
      gl.bindVertexArray(m.vao);
      gl.drawArrays(m.lines ? gl.LINES : gl.TRIANGLES, 0, m.count);
    }
    gl.depthMask(true);
    if (scene.overlay) scene.overlay();
    for (const p of pinList) {
      const s = project(p.at);
      // Lead numbers only where there is room for them.
      p.el.style.display = s && !(p.near && cam.dist > 2200) ? '' : 'none';
      if (s) p.el.style.transform = `translate(${s[0]}px,${s[1]}px) translate(-50%,${p.dot ? '-50%' : '-110%'})`;
    }
  }
  let pinList = [], lastPins = [], here = null;
  // {at, text, bg, fg, go?, drag?: {start(x, y), move(x, y, dx, dy), end()}}
  function pins(list) {
    lastPins = list;
    pinsEl.textContent = '';
    pinList = (here ? list.concat(here) : list).map((p) => {
      const el = document.createElement(p.go || p.drag ? 'button' : 'div');
      el.className = p.drag ? 'pin grab' : p.dot ? 'pin dot' : 'pin'; el.textContent = p.text; el.style.background = p.bg; el.style.color = p.fg || '#fff';
      if (p.go) { el.type = 'button'; el.onclick = p.go; }
      if (p.drag) { el.type = 'button'; el.onpointerdown = (e) => grab(e, p.drag); }
      pinsEl.appendChild(el);
      return { el, at: p.at, near: p.near, dot: p.dot };
    });
    draw();
  }
  // Marks the spot the card is about.
  const mark = (p) => {
    here = p ? { at: p, text: 'Here', bg: '#10203a' } : null;
    pins(lastPins);
    // The card opens on the side away from the spot.
    const s = p && project(p);
    if (s) card.classList.toggle('right', s[0] < cv.clientWidth / 2);
  };
  // A handle is followed on the window: the labels are rebuilt while it moves.
  function grab(e, d) {
    e.preventDefault(); cancelAnimationFrame(anim); showTip(null);
    let px = e.clientX, py = e.clientY;
    d.start(...at(e));
    const move = (ev) => { const [x, y] = at(ev); d.move(x, y, ev.clientX - px, ev.clientY - py); px = ev.clientX; py = ev.clientY; };
    const up = () => { for (const [n, f] of [['pointermove', move], ['pointerup', up], ['pointercancel', up]]) window.removeEventListener(n, f); d.end(); };
    for (const [n, f] of [['pointermove', move], ['pointerup', up], ['pointercancel', up]]) window.addEventListener(n, f);
  }

  // ---------- the card: what the server says about a spot ----------
  const card = $('#card');
  let asking = 0;
  const cardBody = (html) => { card.innerHTML = '<button type="button" class="x" aria-label="Close">×</button>' + html; card.hidden = false; };
  function ask(url) {
    const n = ++asking;
    fetch(url).then((r) => (r.ok ? r.text() : null)).then((h) => { if (n === asking && h !== null) { cardBody(h); card.scrollTop = 0; } }).catch(() => {});
  }
  function shut() { asking++; card.hidden = true; mark(null); }
  card.addEventListener('click', (e) => {
    if (e.target.closest('.x')) { shut(); return; }
    const a = e.target.closest('a.dive');
    if (a && scene && scene.dive && !matchMedia('(prefers-reduced-motion: reduce)').matches) { e.preventDefault(); scene.dive(a.href); }
  });
  window.addEventListener('keydown', (e) => { if (e.key === 'Escape' && !card.hidden) shut(); });
  window.addEventListener('pageshow', () => root.classList.remove('diving'));
  function fly(goal) {
    cancelAnimationFrame(anim);
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) { cam = JSON.parse(JSON.stringify(goal)); draw(); return; }
    const from = JSON.parse(JSON.stringify(cam)), t0 = performance.now();
    const step = (now) => {
      const u = clamp((now - t0) / 700, 0, 1), e = u * u * (3 - 2 * u), mix = (a, b) => a + (b - a) * e;
      cam = { yaw: mix(from.yaw, goal.yaw), pitch: mix(from.pitch, goal.pitch), dist: mix(from.dist, goal.dist), t: lerp(from.t, goal.t, e) };
      draw();
      if (u < 1) anim = requestAnimationFrame(step);
    };
    anim = requestAnimationFrame(step);
  }
  const home = (c) => { cam = JSON.parse(JSON.stringify(c)); draw(); };

  // The item whose point is nearest the pointer on screen.
  function nearest(items, at, x, y, within) {
    let best = null, bd = within;
    for (const it of items) {
      const s = project(at(it));
      if (!s) continue;
      const d = Math.hypot(s[0] - x, s[1] - y);
      if (d < bd) { bd = d; best = it; }
    }
    return best;
  }
  function showTip(html, x, y) {
    if (!html) { tip.hidden = true; return; }
    tip.innerHTML = html; tip.hidden = false;
    tip.style.transform = `translate(${Math.min(x + 14, cv.clientWidth - tip.offsetWidth - 8)}px,${Math.max(8, Math.min(y + 14, cv.clientHeight - tip.offsetHeight - 8))}px)`;
  }

  let drag = null, hover = 0;
  const at = (e) => { const r = cv.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
  cv.addEventListener('contextmenu', (e) => e.preventDefault());
  cv.addEventListener('pointerdown', (e) => {
    cancelAnimationFrame(anim);
    drag = { x: e.clientX, y: e.clientY, pan: (scene && scene.flat) || e.button === 2 || e.shiftKey, moved: 0 };
    cv.setPointerCapture(e.pointerId);
  });
  cv.addEventListener('pointermove', (e) => {
    if (!drag) {
      const [x, y] = at(e);
      cancelAnimationFrame(hover);
      hover = requestAnimationFrame(() => showTip(scene && scene.tip ? scene.tip(x, y) : null, x, y));
      return;
    }
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
    drag.x = e.clientX; drag.y = e.clientY; drag.moved += Math.abs(dx) + Math.abs(dy);
    showTip(null);
    if (drag.pan) {
      // On a flat map the ground stays under the pointer.
      const s = cam.dist / cv.clientHeight * (scene.flat ? 2 * Math.tan(0.3) : 0.7), c = Math.cos(cam.yaw), n = Math.sin(cam.yaw);
      cam.t = [cam.t[0] - dx * s * c - dy * s * n, cam.t[1] - dx * s * n + dy * s * c, cam.t[2]];
    } else {
      cam.yaw -= dx * 0.005; cam.pitch = clamp(cam.pitch + dy * 0.004, 0.08, 1.5);
    }
    draw();
  });
  cv.addEventListener('pointerup', (e) => {
    const click = drag && drag.moved < 4;
    drag = null;
    if (click && scene && scene.click) { const [x, y] = at(e); scene.click(x, y); }
  });
  cv.addEventListener('pointerleave', () => showTip(null));
  // A flat map zooms about the pointer.
  function zoom(by, x, y) {
    const flat = scene && scene.flat, to = clamp(cam.dist * by, flat ? 150 : 60, flat ? 6000 : 14000);
    if (flat) {
      const s = (cam.dist - to) / cv.clientHeight * 2 * Math.tan(0.3);
      cam.t = [cam.t[0] + (x - cv.clientWidth / 2) * s, cam.t[1] - (y - cv.clientHeight / 2) * s, cam.t[2]];
    }
    cam.dist = to;
    draw();
  }
  cv.addEventListener('wheel', (e) => { e.preventDefault(); cancelAnimationFrame(anim); zoom(Math.exp(e.deltaY * 0.001), ...at(e)); }, { passive: false });
  cv.addEventListener('keydown', (e) => {
    const k = { ArrowLeft: ['yaw', 0.12], ArrowRight: ['yaw', -0.12], ArrowUp: ['pitch', 0.08], ArrowDown: ['pitch', -0.08] }[e.key];
    if (k && scene && scene.flat) {
      const by = cam.dist * 0.08, to = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, by], ArrowDown: [0, -by] }[e.key];
      cam.t = [cam.t[0] + to[0], cam.t[1] + to[1], cam.t[2]];
    } else if (k) cam[k[0]] = k[0] === 'pitch' ? clamp(cam.pitch + k[1], 0.08, 1.5) : cam.yaw + k[1];
    else if (e.key === '+' || e.key === '=') zoom(0.85, cv.clientWidth / 2, cv.clientHeight / 2);
    else if (e.key === '-') zoom(1.18, cv.clientWidth / 2, cv.clientHeight / 2);
    else return;
    e.preventDefault(); draw();
  });
  window.addEventListener('resize', draw);

  const getJson = (url) => fetch(url).then((r) => { if (!r.ok) throw new Error(r.status); return r.json(); });
  const fail = () => cv.insertAdjacentHTML('afterend', '<p class="nogl">The 3-D data did not load. Reload the page.</p>');

  // ====================================================================
  // Malaysia: a flat map, north up, coloured by the model's rank.
  // ====================================================================
  const RANK = [[0.012, '#8e0063'], [0.035, '#e8283f'], [0.075, '#ff8a00'], [0.15, '#ffd21f'], [0.3, '#8fd39a'], [0.6, '#e9e4d6']];
  const SPREAD = [[0, '#2436a8'], [0.35, '#2fb6c9'], [0.65, '#ffd21f'], [1, '#e8283f']];
  const OUTSIDE = hex('#9aa4b8');
  const pct = (r) => (r < 0.01 ? 'top 1%' : 'top ' + Math.ceil(r * 100) + '%');

  function malaysia(D) {
    const { nx, ny, lon0, lat1, cell } = D.grid;
    const KX = 111.32 * Math.cos(4 * Math.PI / 180), KY = 110.57; // a flat map in km
    const cx = 101.9, cy = 4.2;
    const toKm = (lon, lat) => [(lon - cx) * KX, (lat - cy) * KY];
    const at = new Int32Array(nx * ny).fill(-1);
    D.cells.forEach((c, k) => { at[c[1] * nx + c[0]] = k; });
    // Smoothed for looks only; the tooltip reads the cell's own numbers.
    const smooth = (of) => {
      const src = D.cells.map(of);
      return D.cells.map((c, k) => {
        let s = 0, w = 0;
        for (let dj = -1; dj <= 1; dj++) for (let di = -1; di <= 1; di++) {
          const i = c[0] + di, j = c[1] + dj;
          const m = i >= 0 && j >= 0 && i < nx && j < ny ? at[j * nx + i] : -1;
          if (m < 0 || D.cells[m][5] !== c[5]) continue;
          const f = (di ? 1 : 2) * (dj ? 1 : 2);
          s += src[m] * f; w += f;
        }
        return w ? s / w : src[k];
      });
    };
    const R = smooth((c) => Math.log(Math.max(c[3], 1e-4))).map(Math.exp);
    const S = smooth((c) => c[4] || 0);
    const sdMax = D.sd_max || 1;
    const xyz = (k) => { const c = D.cells[k], p = toKm(lon0 + (c[0] + 0.5) * cell, lat1 - (c[1] + 0.5) * cell); return [p[0], p[1], 0]; };

    let land = null;
    function colour(spread) {
      free(land);
      const t = T(), up = [0, 0, 1];
      const vert = (i, j) => [...toKm(lon0 + (i + 0.5) * cell, lat1 - (j + 0.5) * cell), 0];
      for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
        const q = [[i, j], [i, j + 1], [i + 1, j + 1], [i + 1, j]];
        const ks = q.map(([a, b]) => at[b * nx + a]);
        const first = ks.find((k) => k >= 0);
        if (first === undefined || ks.filter((k) => k >= 0).length < 3) continue;
        for (const v of [0, 1, 2, 0, 2, 3]) {
          const [a, b] = q[v], k = ks[v] >= 0 ? ks[v] : first;
          const c = D.cells[k], known = c[5] === 1 && (!spread || c[4] !== null);
          push(t, vert(a, b), up, !known ? OUTSIDE : spread ? ramp(SPREAD, S[k] / sdMax) : ramp(RANK, R[k]));
          t.q.push(known && !spread ? R[k] : -1);
        }
      }
      land = mesh(t, { flat: 1 });
    }
    colour(false);

    // ---- borders, names, latitude and longitude, drawn over the colours ----
    const over = $('#over');
    const node = (tag, attrs, into) => {
      const e = document.createElementNS('http://www.w3.org/2000/svg', tag);
      for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
      return into.appendChild(e);
    };
    const shapes = node('g', {}, over), grid = node('g', {}, over), dots = node('g', {}, over), names = node('g', {}, over);
    const path = (rings) => rings.map((r) => 'M' + r.map(([lon, lat]) => toKm(lon, lat).map((v) => v.toFixed(2)).join(' ')).join('L') + 'Z').join('');
    for (const n of D.borders.neighbours) node('path', { class: 'abroad', d: path(n.rings) }, shapes);
    for (const s of D.borders.states) node('path', { class: 'state', d: path(s.rings) }, shapes);
    // Biggest state first, so it keeps its name when labels would collide.
    const width = (s) => Math.max(...s.rings.map((r) => Math.max(...r.map((p) => p[0])) - Math.min(...r.map((p) => p[0]))));
    const labels = D.borders.states.map((s) => ({ ...s, cls: 'name', wide: width(s) })).sort((a, b) => b.wide - a.wide)
      .concat(D.borders.neighbours.flatMap((n) => n.labels.map((l) => ({ ...l, cls: 'other', wide: 9 }))));
    const sites = D.sites.map((s) => ({ s, p: [...toKm(s.lon, s.lat), 0], test: false }))
      .concat(D.east_sites.map((s) => ({ s, p: [...toKm(s.lon, s.lat), 0], test: true })));
    const circles = sites.map((x) => node('circle', { class: x.test ? 'test' : 'site' }, dots));
    function overlay() {
      const o = project([0, 0, 0]), a = project([100, 0, 0]), b = project([0, 100, 0]);
      if (!o || !a || !b) return;
      const kx = (a[0] - o[0]) / 100, ky = (b[1] - o[1]) / 100, w = cv.clientWidth, h = cv.clientHeight;
      shapes.setAttribute('transform', `matrix(${kx} 0 0 ${ky} ${o[0]} ${o[1]})`);
      const px = (lon, lat) => { const p = toKm(lon, lat); return [o[0] + p[0] * kx, o[1] + p[1] * ky]; };
      grid.textContent = ''; names.textContent = '';
      // A line every so many degrees, kept about a hand's width apart.
      const step = [0.1, 0.25, 0.5, 1, 2, 5].find((s) => s * KX * kx >= 90) || 5;
      const lons = [cx + (0 - o[0]) / kx / KX, cx + (w - o[0]) / kx / KX], lats = [cy + (h - o[1]) / ky / KY, cy + (0 - o[1]) / ky / KY];
      const say = (v, plus, minus) => `${+Math.abs(v).toFixed(2)}°${v < 0 ? minus : plus}`;
      for (let v = Math.ceil(lons[0] / step) * step; v <= lons[1]; v += step) {
        const x = px(v, cy)[0];
        node('line', { x1: x, x2: x, y1: 0, y2: h }, grid);
        if (x > 30 && x < w - 40) node('text', { class: 'deg', x: x + 4, y: 58 }, grid).textContent = say(v, 'E', 'W');
      }
      for (let v = Math.ceil(lats[0] / step) * step; v <= lats[1]; v += step) {
        const y = px(cx, v)[1];
        node('line', { x1: 0, x2: w, y1: y, y2: y }, grid);
        if (y > 70) node('text', { class: 'deg', x: 6, y: y - 4 }, grid).textContent = say(v, 'N', 'S');
      }
      const placed = [];
      for (const l of labels) {
        const [x, y] = px(l.lon, l.lat), half = l.name.length * 3.5;
        // No room: the state is too small on screen, or a name is already there.
        if (l.wide * KX * kx < half || placed.some((q) => Math.abs(q[0] - x) < q[2] + half && Math.abs(q[1] - y) < 13)) continue;
        placed.push([x, y, half]);
        node('text', { class: l.cls, x, y }, names).textContent = l.name;
      }
      const r = clamp(kx * 2.2, 2.5, 6);
      sites.forEach((s, k) => {
        const q = project(s.p);
        if (q) { circles[k].setAttribute('cx', q[0]); circles[k].setAttribute('cy', q[1]); circles[k].setAttribute('r', r); }
      });
    }

    // All views look straight down, north up.
    const down = (dist, lon, lat) => ({ yaw: 0, pitch: 1.5705, dist, t: [...toKm(lon, lat), 0] });
    const across = () => Math.tan(0.3) * cv.clientWidth / Math.max(cv.clientHeight, 1);
    const views = {
      // All of Malaysia, as wide as the window needs.
      malaysia: () => down(Math.max(2201, 1150 / across()), 109.4, 3.2),
      peninsula: () => down(1300, 102.9, 3.6),
      borneo: () => down(Math.max(1940, 780 / across()), 112.8, 3.5), // wide enough that the key leaves western Sarawak clear
    };
    const goTo = (p) => fly({ yaw: 0, pitch: 1.5705, dist: 420, t: [p[0], p[1], 0] });
    const about = (lon, lat) => ask(`/discovery/spot?lon=${lon}&lat=${lat}`);
    const visit = (p, spot) => { card.classList.remove('right'); goTo(p); mark(null); about(spot.lon, spot.lat); };
    const leads = D.leads.map((l, k) => ({ l, k, p: [...toKm(l.lon, l.lat), 0] }));
    const target = [...toKm(D.target.lon, D.target.lat), 0];
    pins(leads.map((x) => ({ at: x.p, text: String(x.k + 1), bg: '#1757ff', go: () => visit(x.p, x.l), near: true, dot: true }))
      .concat([{ at: target, text: 'Test here first', bg: '#e8283f', go: () => visit(target, D.target) }]));

    const me = {
      best: 1,
      flat: true,
      overlay,
      meshes: () => [land],
      tip(x, y) {
        const s = nearest(sites, (i) => i.p, x, y, 10);
        if (s) {
          return `<b>${esc(s.s.name)}</b><br>${esc(s.s.status)}<br>` +
            (s.test ? 'Test site, never trained on: ' + esc(s.s.rank_text) : 'Hidden from the model, it ranked in the ' + pct(s.s.rank));
        }
        const k = nearest(D.cells.keys(), xyz, x, y, 14);
        if (k === null) return null;
        const c = D.cells[k], lon = lon0 + (c[0] + 0.5) * cell, lat = lat1 - (c[1] + 0.5) * cell;
        return `<b>${c[5] ? pct(c[3]) + ' of its region' : 'No rank here'}</b><br>${lat.toFixed(3)}°N ${lon.toFixed(3)}°E · ${c[2]} m` +
          (c[5] ? (c[4] === null ? '' : `<br>moves ±${Math.round(c[4] * 100)}% when the sites are redrawn`) : '<br>unlike any ground the model learned from') + '<br><b>Click to ask why</b>';
      },
      click(x, y) {
        const k = nearest(D.cells.keys(), xyz, x, y, 14);
        if (k === null) { shut(); return; }
        const c = D.cells[k];
        mark(xyz(k));
        about(lon0 + (c[0] + 0.5) * cell, lat1 - (c[1] + 0.5) * cell);
      },
    };

    const best = $('#best');
    const narrow = () => {
      const v = +best.value, n = D.sites.length;
      me.best = v >= 100 ? 1 : v / 100;
      $('#bestout').textContent = v >= 100 ? `All ground: all ${n} known sites` : `The best ${v}% of ground holds ${D.found[v]} of ${n} hidden sites`;
      const line = $('.wchart .at');
      if (line) { const x = +line.dataset.x0 + v / 100 * (+line.dataset.x1 - +line.dataset.x0); line.setAttribute('x1', x); line.setAttribute('x2', x); }
      draw();
    };
    best.addEventListener('input', narrow);
    document.querySelectorAll('input[name=colour]').forEach((r) => r.addEventListener('change', () => {
      const spread = r.value === 'sd';
      colour(spread);
      $('#key-rank').hidden = spread; $('#key-sd').hidden = !spread;
      best.disabled = spread;
      draw();
    }));
    document.querySelectorAll('[data-fly]').forEach((b) => b.addEventListener('click', () => fly(views[b.dataset.fly]())));
    home(views.malaysia());
    narrow();
    return me;
  }

  // ====================================================================
  // The tenement: six clues combined (E5), and the draws behind them.
  // ====================================================================
  const WARM = [[0, '#c4ecdf'], [0.15, '#55c795'], [0.35, '#ffd21f'], [0.6, '#ff8a00'], [0.82, '#e8283f'], [1, '#8e0063']];

  // Which cells each draw of the weights puts in the top share; ties on the
  // line share the last places, as the engine does (a Rust test checks that
  // the counts after every draw equal its chance map).
  function topSets(D) {
    const n = D.grid.nx * D.grid.ny, L = D.layers, k = Math.max(1, Math.ceil(n * D.top_share));
    const score = new Float64Array(n), idx = new Array(n), out = [];
    for (const w of D.draws) {
      const tot = w.reduce((a, b) => a + b, 0);
      if (tot <= 0) continue;
      for (let c = 0; c < n; c++) {
        let sum = 0;
        for (let l = 0; l < L.length; l++) sum += L[l].values[c] * w[l];
        score[c] = sum / tot; idx[c] = c;
      }
      idx.sort((a, b) => score[b] - score[a]);
      const cut = score[idx[k - 1]];
      let above = 0;
      while (score[idx[above]] > cut) above++;
      let end = above;
      while (end < n && score[idx[end]] === cut) end++;
      const share = (k - above) / (end - above);
      out.push(idx.slice(0, end).map((c, i) => [c, i < above ? 1 : share]));
    }
    return out;
  }

  function tenement() {
    const form = $('#discf'), call = $('#call');
    let D = null, ground = null, marks = {}, tops = null, timer = 0, loading = 0;
    const Z = 3; // heights drawn three times taller
    const wanted = (k) => { const el = document.querySelector(`[data-show=${k}]`); return el ? el.checked : false; };
    const chosen = () => { const r = form.querySelector('input[name=view]:checked'); return r ? r.value : 'ptop'; };
    const centre = (c) => { const g = D.grid; return [g.x0 + (c % g.nx + 0.5) * g.cell, g.y0 + (Math.floor(c / g.nx) + 0.5) * g.cell]; };
    let mid = [0, 0, 0];
    const zi = (i, j) => (D.terrain[clamp(j, 0, D.grid.ny - 1) * D.grid.nx + clamp(i, 0, D.grid.nx - 1)] - mid[2]) * Z;
    const zAt = (x, y) => zi(Math.floor((x - D.grid.x0) / D.grid.cell), Math.floor((y - D.grid.y0) / D.grid.cell));
    const local = (x, y, up) => [x - mid[0], y - mid[1], zAt(x, y) + (up || 0)];
    const cellAt = (c) => { const p = centre(c); return local(p[0], p[1]); };

    function values() {
      const t = +call.value;
      if (t > 0 && tops) {
        const n = new Float64Array(D.grid.nx * D.grid.ny);
        for (let r = 0; r < t && r < tops.length; r++) for (const [c, w] of tops[r]) n[c] += w;
        return n.map((v) => v / t);
      }
      const v = chosen();
      if (v === 'mean') return D.map.mean;
      if (v === 'sd') { const mx = D.map.sd.reduce((a, b) => Math.max(a, b), 1e-9); return D.map.sd.map((x) => x / mx); }
      const layer = D.layers.find((l) => l.key === v);
      return layer ? layer.values : D.map.p_top;
    }
    function paint() {
      const g = D.grid, V = values(), t = T();
      free(ground);
      for (let j = 0; j < g.ny - 1; j++) for (let i = 0; i < g.nx - 1; i++) {
        const q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]];
        for (const k of [0, 1, 2, 0, 2, 3]) {
          const [a, b] = q[k], c = b * g.nx + a, p = centre(c);
          const n = norm([-(zi(a + 1, b) - zi(a - 1, b)) / (2 * g.cell), -(zi(a, b + 1) - zi(a, b - 1)) / (2 * g.cell), 1]);
          push(t, [p[0] - mid[0], p[1] - mid[1], zi(a, b)], n, ramp(WARM, V[c]));
        }
      }
      ground = mesh(t, {});
      draw();
    }
    function lines(pts, col) {
      const t = T();
      for (const [a, b] of pts) {
        const steps = 80;
        for (let k = 0; k < steps; k++) {
          const p = lerp([a[0], a[1], 0], [b[0], b[1], 0], k / steps), q = lerp([a[0], a[1], 0], [b[0], b[1], 0], (k + 1) / steps);
          tube(t, local(p[0], p[1], 12), local(q[0], q[1], 12), 7, col, 6);
        }
      }
      return mesh(t, {});
    }
    function build() {
      Object.values(marks).forEach(free);
      const posts = (list, r, h, col) => {
        const t = T();
        for (const [x, y] of list) tube(t, local(x, y), local(x, y, h), r, col, 8);
        return mesh(t, {});
      };
      const tgt = T(), nxt = T();
      for (const t of D.targets) {
        const col = hex(t.tested ? '#10203a' : '#e8283f');
        tube(tgt, local(t.x, t.y), local(t.x, t.y, 330), 8, col, 12);
        tube(tgt, local(t.x, t.y, 330), local(t.x, t.y, 390), 28, col, 24);
      }
      for (const p of D.next) {
        tube(nxt, local(p.x, p.y), local(p.x, p.y, 180), 6, hex('#1757ff'), 12);
        tube(nxt, local(p.x, p.y, 180), local(p.x, p.y, 222), 20, hex('#1757ff'), 24);
      }
      marks = {
        targets: mesh(tgt, {}), next: mesh(nxt, {}),
        collars: posts(D.collars, 12, 70, hex('#10203a')),
        soil: posts(D.soil, 7, 12, hex('#566583')),
        shears: lines(D.shears.map((s) => [s.a, s.b]), hex('#10203a')),
        nogo: lines(D.nogo.map((p, i) => [p, D.nogo[(i + 1) % D.nogo.length]]), hex('#0b7a4b')),
      };
      show();
    }
    function show() {
      for (const k of ['targets', 'next', 'collars', 'soil', 'shears']) if (marks[k]) marks[k].on = wanted(k);
      // Targets go last so their labels sit on top: the headline names one.
      pins((wanted('next') ? D.next.map((p) => ({ at: local(p.x, p.y, 245), text: 'S' + p.rank, bg: '#1757ff' })) : [])
        .concat(wanted('targets') ? D.targets.map((t, k) => ({ at: local(t.x, t.y, 420), text: 'T' + t.rank, bg: t.tested ? '#10203a' : '#e8283f', go: () => flyTo(k) })) : []));
    }
    let spot = null;
    function askSpot() {
      const q = new URLSearchParams(new FormData(form));
      q.set('x', spot[0]); q.set('y', spot[1]);
      ask('/discovery/spot?' + q);
    }
    const flyTo = (k) => { const t = D.targets[k]; fly({ yaw: cam.yaw, pitch: 0.75, dist: 2600, t: local(t.x, t.y) }); spot = [t.x, t.y]; mark(null); askSpot(); };
    function stop() { clearInterval(timer); timer = 0; $('#play').textContent = 'Play'; }
    function step() {
      const t = +call.value, n = tops ? tops.length : 0;
      $('#callout').textContent = t ? `After ${t} of ${n} draws: colour is how often each spot came out on top` : '';
      paint();
    }
    function play() {
      if (timer) { stop(); return; }
      tops = tops || topSets(D);
      if (+call.value >= tops.length) call.value = 0;
      $('#play').textContent = 'Pause';
      timer = setInterval(() => {
        call.value = Math.min(+call.value + 2, tops.length);
        step();
        if (+call.value >= tops.length) stop();
      }, 120);
    }
    function load(first) {
      const q = new URLSearchParams(new FormData(form)), ask = ++loading;
      getJson('/discovery/scene.json?' + q).then((d) => {
        if (ask !== loading || d.error) return;
        D = d; tops = null; stop(); call.value = 0; $('#callout').textContent = '';
        if (first) {
          const g = D.grid;
          mid = [g.x0 + g.nx * g.cell / 2, g.y0 + g.ny * g.cell / 2, D.terrain.reduce((a, b) => a + b, 0) / D.terrain.length];
          scene = me;
          home({ yaw: -0.4, pitch: 0.82, dist: 7200, t: [0, -150, 0] });
        }
        build(); paint();
        if (spot && !card.hidden) askSpot();
      }).catch(fail);
    }
    const me = {
      meshes: () => [ground, ...Object.values(marks)],
      tip(x, y) {
        if (!D) return null;
        const c = nearest(Array.from(D.terrain.keys()), cellAt, x, y, 18);
        if (c === null) return null;
        const p = centre(c);
        return `<b>${Math.round(D.map.p_top[c] * 100)}% chance of a target</b><br>${esc(D.rocks[D.rock[c]])}, ${Math.round(p[0])} E ${Math.round(p[1])} N<br>score ${D.map.mean[c].toFixed(2)} ± ${D.map.sd[c].toFixed(2)}<br>` +
          '<b>Click to ask why</b>';
      },
      click(x, y) {
        if (!D) return;
        const c = nearest(Array.from(D.terrain.keys()), cellAt, x, y, 18);
        if (c === null) { shut(); return; }
        spot = centre(c);
        mark(cellAt(c));
        askSpot();
      },
      // Down into the ground at the spot, then on to the deposit under it.
      dive(href) {
        const [x, y] = new URL(href).searchParams.get('at').split(',').map(Number);
        fly({ yaw: cam.yaw, pitch: 1.45, dist: 500, t: local(x, y) });
        root.classList.add('diving');
        setTimeout(() => location.assign(href), 850);
      },
    };

    let wait = 0;
    form.addEventListener('input', (e) => {
      if (e.target === call) { e.stopPropagation(); stop(); tops = tops || (D && topSets(D)); step(); return; }
      if (/^(w_|sd$|top$)/.test(e.target.name || '')) { clearTimeout(wait); wait = setTimeout(load, 200); }
    });
    form.addEventListener('change', (e) => {
      if (e.target === call) { e.stopPropagation(); return; }
      if (e.target.dataset.show) { e.stopPropagation(); show(); }
      else if (e.target.name === 'view') paint();
      else if (e.target.name === 'nogo') load();
    });
    form.addEventListener('submit', (e) => e.preventDefault());
    document.addEventListener('click', (e) => {
      const b = e.target.closest('[data-target]');
      if (b && D) flyTo(+b.dataset.target);
    });
    $('#play').addEventListener('click', () => D && play());
    $('#stop').addEventListener('click', () => { stop(); call.value = 0; if (D) step(); });
    load(true);
  }

  // ====================================================================
  // The deposit: smooth shells of the estimated grade, the holes, the pit.
  // ====================================================================
  const GRADE = [[0.3, '#6f8fe0'], [0.5, '#ffd02a'], [1.5, '#ff7a00'], [2, '#ff2d78'], [6, '#ff2d78']];
  const TETS = [[0, 5, 1, 6], [0, 1, 2, 6], [0, 2, 3, 6], [0, 3, 7, 6], [0, 7, 4, 6], [0, 4, 5, 6]];
  const CORNER = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]];

  // The block grades made finer and smoothed. For the eye only: every number
  // on the screen comes from the server's block model.
  function field(g, grade, up) {
    const nx = (g.nx + 1) * up + 1, ny = (g.ny + 1) * up + 1, nz = (g.nz + 1) * up + 1, F = new Float32Array(nx * ny * nz);
    const raw = (i, j, k) => (i < 0 || j < 0 || k < 0 || i >= g.nx || j >= g.ny || k >= g.nz ? 0 : grade[(k * g.ny + j) * g.nx + i]);
    for (let z = 0; z < nz; z++) for (let y = 0; y < ny; y++) for (let x = 0; x < nx; x++) {
      const u = x / up - 1, v = y / up - 1, w = z / up - 1, i = Math.floor(u), j = Math.floor(v), k = Math.floor(w), a = u - i, b = v - j, c = w - k;
      let s = 0;
      for (let n = 0; n < 8; n++) {
        const di = n & 1, dj = n >> 1 & 1, dk = n >> 2 & 1;
        s += raw(i + di, j + dj, k + dk) * (di ? a : 1 - a) * (dj ? b : 1 - b) * (dk ? c : 1 - c);
      }
      F[(z * ny + y) * nx + x] = s;
    }
    const was = new Float32Array(F.length);
    for (let pass = 0; pass < up + 1; pass++) for (const st of [1, nx, nx * ny]) {
      was.set(F);
      for (let n = st; n < F.length - st; n++) F[n] = (was[n - st] + 2 * was[n] + was[n + st]) / 4;
    }
    return { F, nx, ny, nz, up };
  }

  // The surface where the field equals `level`, by marching tetrahedra.
  function iso(g, f, level, col, mid) {
    const { F, nx, ny, nz, up } = f, t = T(), v = new Float64Array(8);
    const step = CORNER.map(([a, b, c]) => (c * ny + b) * nx + a);
    const val = (x, y, z) => F[(clamp(z, 0, nz - 1) * ny + clamp(y, 0, ny - 1)) * nx + clamp(x, 0, nx - 1)];
    const grad = (x, y, z) => [(val(x + 1, y, z) - val(x - 1, y, z)) / g.dx, (val(x, y + 1, z) - val(x, y - 1, z)) / g.dy, (val(x, y, z + 1) - val(x, y, z - 1)) / g.dz];
    const world = (q) => [g.x0 + (q[0] / up - 0.5) * g.dx - mid[0], g.y0 + (q[1] / up - 0.5) * g.dy - mid[1], g.z0 + (q[2] / up - 0.5) * g.dz - mid[2]];
    for (let z = 0; z < nz - 1; z++) for (let y = 0; y < ny - 1; y++) for (let x = 0; x < nx - 1; x++) {
      const at = (z * ny + y) * nx + x;
      let above = 0;
      for (let c = 0; c < 8; c++) { v[c] = F[at + step[c]]; if (v[c] >= level) above++; }
      if (above === 0 || above === 8) continue;
      const edge = (a, b) => {
        const s = (level - v[a]) / (v[b] - v[a]), A = CORNER[a], B = CORNER[b];
        const pa = [x + A[0], y + A[1], z + A[2]], pb = [x + B[0], y + B[1], z + B[2]];
        return { p: world(lerp(pa, pb, s)), n: norm(scl(lerp(grad(...pa), grad(...pb), s), -1)) };
      };
      for (const tet of TETS) {
        const ins = tet.filter((k) => v[k] >= level), outs = tet.filter((k) => v[k] < level);
        if (!ins.length || !outs.length) continue;
        let pts;
        if (ins.length === 1) pts = outs.map((o) => edge(ins[0], o));
        else if (outs.length === 1) pts = ins.map((i) => edge(i, outs[0]));
        else {
          const q = [edge(ins[0], outs[0]), edge(ins[0], outs[1]), edge(ins[1], outs[1]), edge(ins[1], outs[0])];
          pts = [q[0], q[1], q[2], q[0], q[2], q[3]];
        }
        for (const q of pts) push(t, q.p, q.n, col);
      }
    }
    return t;
  }

  function deposit() {
    const form = $('#exf'), when = $('#when');
    let D = null, mid = [0, 0, 0], m = {}, timer = 0, loading = 0, first = true, shown = [], dragging = false, sent = 0;
    // Where the dive from the tenement came down, if it did.
    const query = new URLSearchParams(location.search), under = (query.get('at') || '').split(',').map(Number), from = query.get('from') || 'the spot';
    const arrived = under.length === 2 && under.every(Number.isFinite);
    const input = (name) => form.querySelector(`[name=${name}]`);
    const groundAt = (x, y) => { const g = D.grid; return D.ground[clamp(Math.floor((y - g.y0) / g.dy), 0, g.ny - 1) * g.nx + clamp(Math.floor((x - g.x0) / g.dx), 0, g.nx - 1)]; };
    // Tells the page a value moved, at most five times a second while dragging.
    const tell = (el, now) => { if (now || performance.now() - sent > 200) { sent = performance.now(); el.dispatchEvent(new Event('input', { bubbles: true })); } };
    const predicting = () => { const p = $('#ex-pred'); if (p) cardBody(p.innerHTML); };
    new MutationObserver(() => { if (!card.hidden) predicting(); }).observe($('.space .panel'), { childList: true, subtree: true });
    const mining = () => form.querySelector('input[name=mode]:checked').value === 'mine';
    const wanted = (k) => form.querySelector(`[data-show=${k}]`).checked;
    const local = (p) => [p[0] - mid[0], p[1] - mid[1], p[2] - mid[2]];
    const column = (c) => { const g = D.grid; return [g.x0 + (c % g.nx + 0.5) * g.dx, g.y0 + (Math.floor(c / g.nx) + 0.5) * g.dy, D.ground[c]]; };
    const centre = (n) => { const g = D.grid; return [g.x0 + (n % g.nx + 0.5) * g.dx, g.y0 + (Math.floor(n / g.nx) % g.ny + 0.5) * g.dy, g.z0 + (Math.floor(n / (g.nx * g.ny)) + 0.5) * g.dz]; };
    const drop = (...keys) => keys.forEach((k) => { free(m[k]); m[k] = null; });

    // The gold, the holes and the ground as they stand at this step.
    function rebuild(up) {
      const g = D.grid, b = D.blocks, step = +when.value, mine = mining();
      const drilled = mine ? D.holes.length : step, years = mine ? step : 0;
      const grade = new Float32Array(g.nx * g.ny * g.nz), floor = new Float32Array(g.nx * g.ny).fill(Infinity);
      shown = [];
      for (let i = 0; i < b.idx.length; i++) {
        const n = b.idx[i];
        if (b.year[i] !== null && b.year[i] < years) {
          const c = n % (g.nx * g.ny), z = g.z0 + Math.floor(n / (g.nx * g.ny)) * g.dz;
          floor[c] = Math.min(floor[c], z);
          continue;
        }
        if (b.grade[i] === null) continue;
        if (drilled < D.holes.length && (b.stage[i] === null || b.stage[i] >= drilled)) continue;
        grade[n] = b.grade[i];
        if (b.grade[i] >= D.cutoff) shown.push(i);
      }
      drop('outer', 'middle', 'core', 'holes', 'surface', 'grid', 'pit');
      const f = field(g, grade, up), shell = (level, col, o) => mesh(iso(g, f, level, hex(col), mid), o);
      m.core = D.cutoff < 2 ? shell(2, '#ff2d78', {}) : null;
      m.middle = D.cutoff < 1.5 ? shell(1.5, '#ff6a00', { a: 0.26, glass: 1 }) : null;
      m.outer = shell(D.cutoff, D.cutoff >= 2 ? '#ff2d78' : D.cutoff >= 1.5 ? '#ff6a00' : '#ffc21a', { a: D.cutoff >= 1.5 ? 0.4 : 0.17, glass: 1 });

      // The pit floor under each column, smoothed from the mined blocks.
      const depth = new Float32Array(g.nx * g.ny);
      for (let c = 0; c < depth.length; c++) depth[c] = floor[c] === Infinity ? 0 : Math.max(0, D.ground[c] - floor[c]);
      for (let pass = 0; pass < 2; pass++) {
        const was = depth.slice();
        for (let j = 1; j < g.ny - 1; j++) for (let i = 1; i < g.nx - 1; i++) {
          const c = j * g.nx + i;
          depth[c] = (was[c] * 4 + 2 * (was[c - 1] + was[c + 1] + was[c - g.nx] + was[c + g.nx]) + was[c - g.nx - 1] + was[c - g.nx + 1] + was[c + g.nx - 1] + was[c + g.nx + 1]) / 16;
        }
      }
      // Ground and depth at any point, in column units.
      const bilinear = (A, u, v) => {
        const i = clamp(Math.floor(u), 0, g.nx - 2), j = clamp(Math.floor(v), 0, g.ny - 2), a = clamp(u - i, 0, 1), b = clamp(v - j, 0, 1), c = j * g.nx + i;
        return (A[c] * (1 - a) + A[c + 1] * a) * (1 - b) + (A[c + g.nx] * (1 - a) + A[c + g.nx + 1] * a) * b;
      };
      const air = (p) => p[2] > bilinear(D.ground, (p[0] - g.x0) / g.dx - 0.5, (p[1] - g.y0) / g.dy - 0.5) - bilinear(depth, (p[0] - g.x0) / g.dx - 0.5, (p[1] - g.y0) / g.dy - 0.5) + 2;

      const h = T();
      for (const hole of D.holes) {
        if (hole.order >= drilled) continue;
        const latest = !mine && hole.order === drilled - 1 && drilled < D.holes.length;
        // Rock that has been dug takes its piece of the hole with it.
        const gone = (p) => years > 0 && air(p);
        for (let k = 1; k < hole.trace.length; k++) if (!gone(hole.trace[k])) tube(h, local(hole.trace[k - 1]), local(hole.trace[k]), latest ? 2 : 1, hex(latest ? '#ffffff' : '#a9bbee'), 6);
        for (const a of hole.assays) if (a[6] >= 0.3 && !gone(a.slice(0, 3))) tube(h, local(a.slice(0, 3)), local(a.slice(3, 6)), 2 + Math.min(a[6], 6) * 0.65, ramp(GRADE, a[6]), 10);
        if (!gone(hole.trace[0])) {
          const c = local(hole.trace[0]);
          tube(h, c, add(c, [0, 0, latest ? 40 : 3]), latest ? 2.5 : 3.5, hex('#ffffff'), 14);
        }
      }
      m.holes = mesh(h, {});

      // The ground, three times finer than the blocks so the pit rim is smooth.
      const F = 3, W = (g.nx - 1) * F + 1, H = (g.ny - 1) * F + 1, Z = new Float32Array(W * H), Dp = new Float32Array(W * H);
      for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) {
        Dp[j * W + i] = bilinear(depth, i / F, j / F);
        Z[j * W + i] = bilinear(D.ground, i / F, j / F) - Dp[j * W + i];
      }
      const z = (i, j) => Z[clamp(j, 0, H - 1) * W + clamp(i, 0, W - 1)];
      const at = (i, j) => local([g.x0 + (i / F + 0.5) * g.dx, g.y0 + (j / F + 0.5) * g.dy, z(i, j)]);
      const normal = (i, j) => norm([-(z(i + 1, j) - z(i - 1, j)) * F / (2 * g.dx), -(z(i, j + 1) - z(i, j - 1)) * F / (2 * g.dy), 1]);
      const rock = (d) => { const c = ramp([[0, '#ffd9a0'], [50, '#ff9a4d'], [120, '#c4508a'], [220, '#6b3fa8']], d); return Math.floor(d / 10) % 2 ? scl(c, 0.86) : c; };
      const surf = T(), pit = T(), lines = T(), up3 = [0, 0, 1];
      for (let j = 0; j < H - 1; j++) for (let i = 0; i < W - 1; i++) {
        const q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]];
        const dug = q.some(([a, b]) => Dp[b * W + a] > 1.5);
        for (const k of [0, 1, 2, 0, 2, 3]) {
          const [a, b] = q[k];
          if (dug) push(pit, at(a, b), normal(a, b), rock(Dp[b * W + a]));
          else push(surf, at(a, b), up3, hex('#5f86e8'));
        }
      }
      for (let j = 0; j < H; j += 3 * F) for (let i = 0; i < W - 1; i++) { push(lines, at(i, j), up3, hex('#4a68b8')); push(lines, at(i + 1, j), up3, hex('#4a68b8')); }
      for (let i = 0; i < W; i += 3 * F) for (let j = 0; j < H - 1; j++) { push(lines, at(i, j), up3, hex('#4a68b8')); push(lines, at(i, j + 1), up3, hex('#4a68b8')); }
      m.surface = mesh(surf, { a: 0.07, flat: 1 });
      m.grid = mesh(lines, { lines: true, flat: 1, a: 0.7 });
      m.pit = pit.p.length ? mesh(pit, { a: 0.62 }) : null;
      $('#whenout').textContent = mine ? (step ? D.pit.years[step - 1].say : D.pit.say) : D.drilled[step].say;
      show();
    }

    // The marks that do not move with time.
    function marks() {
      drop('next', 'plan', 'programme', 'ellipsoid');
      const dashes = (t, pts, r, col) => {
        const a = local(pts[0]), b = local(pts[pts.length - 1]), n = Math.max(1, Math.round(Math.hypot(...sub(b, a)) / 16));
        for (let k = 0; k < n; k++) tube(t, lerp(a, b, k / n), lerp(a, b, (k + 0.6) / n), r, col, 8);
      };
      const nx = T(), pl = T(), pr = T(), s = D.next[0];
      if (s) {
        dashes(nx, [[s.x, s.y, s.z], [s.x, s.y, s.z + 90]], 3, hex('#35e0ff'));
        tube(nx, local([s.x, s.y, s.z + 90]), local([s.x, s.y, s.z + 100]), 7, hex('#35e0ff'), 20);
      }
      dashes(pl, D.plan.path, 2.6, hex('#ffffff'));
      for (const h of D.planned) dashes(pr, h.path, 1.8, hex('#b9c6da'));
      const e = D.ellipsoid, el = T();
      for (const [u, v] of [[0, 1], [0, 2], [1, 2]]) for (let k = 0; k < 64; k++) for (const j of [k, k + 1]) {
        const g = j / 64 * Math.PI * 2;
        push(el, local(add(e.centre, add(scl(e.axes[u], e.ranges[u] * Math.cos(g)), scl(e.axes[v], e.ranges[v] * Math.sin(g))))), [0, 0, 1], hex('#ffffff'));
      }
      Object.assign(m, { next: mesh(nx, {}), plan: mesh(pl, {}), programme: mesh(pr, {}), ellipsoid: mesh(el, { lines: true, flat: 1 }) });
    }

    // Show or hide parts, place the labels, set the slab.
    function show() {
      if (!D) return;
      const body = wanted('body');
      for (const k of ['outer', 'middle', 'core']) if (m[k]) m[k].on = body;
      if (m.holes) m.holes.on = wanted('holes');
      for (const k of ['surface', 'grid', 'pit']) if (m[k]) m[k].on = wanted('ground');
      if (m.next) m.next.on = wanted('next');
      if (m.ellipsoid) m.ellipsoid.on = wanted('ellipsoid');
      const q = D.section, v = (name) => +form.querySelector(`[name=${name}]`).value;
      me.slab = wanted('slice') ? [q.sx, q.sy, v('offset') - ((mid[0] - q.cx) * q.sx + (mid[1] - q.cy) * q.sy), v('width') / 2] : null;
      const s = D.next[0], list = [];
      if (s && wanted('next')) list.push({ at: local([s.x, s.y, s.z + 112]), text: 'Drill here next', bg: '#35e0ff', fg: '#06223a' });
      list.push({ at: local([D.plan.path[0][0], D.plan.path[0][1], D.plan.path[0][2] + 8]), text: '✥ ' + D.plan.id, bg: '#ffffff', fg: '#10203a', drag: moveHole });
      if (arrived) list.push({ at: local([under[0], under[1], groundAt(...under) + 45]), text: from + ' is here', bg: '#e8283f' });
      const slab = me.slab;
      const kept = slab ? list.filter((p) => Math.abs(p.at[0] * slab[0] + p.at[1] * slab[1] - slab[2]) <= slab[3]) : list;
      if (slab) kept.push({ at: slabAt(v('offset')), text: '⇔ Drag the slice', bg: '#ffffff', fg: '#10203a', drag: moveSlice });
      pins(kept);
    }
    // The point at the middle of the slab, a little above the ground.
    const slabAt = (offset) => { const q = D.section, x = q.cx + q.sx * offset, y = q.cy + q.sy * offset; return local([x, y, groundAt(x, y) + 70]); };

    // The planned hole follows the pointer over the ground.
    let slip = [0, 0];
    const moveHole = {
      start(x, y) {
        const s = project(local(D.plan.path[0]));
        slip = s ? [s[0] - x, s[1] - y] : [0, 0];
        dragging = true; stop(); here = null; predicting();
      },
      move(x, y) {
        const c = nearest(Array.from(D.ground.keys()), (c) => local(column(c)), x + slip[0], y + slip[1], 60);
        if (c === null) return;
        const p = column(c), by = sub(p, D.plan.path[0]);
        if (!by[0] && !by[1]) return;
        D.plan.path = D.plan.path.map((q) => add(q, by));
        input('x').value = Math.round(p[0]);
        input('y').value = Math.round(p[1]);
        marks(); show(); tell(input('x'));
      },
      end() { dragging = false; tell(input('x'), true); },
    };
    // The slab follows the pointer along the deposit.
    let slid = 0;
    const moveSlice = {
      start() { slid = +input('offset').value; },
      move(x, y, dx, dy) {
        const el = input('offset'), a = project(slabAt(slid)), b = project(slabAt(slid + 100));
        const vx = a && b ? (b[0] - a[0]) / 100 : 0, vy = a && b ? (b[1] - a[1]) / 100 : 0, len = vx * vx + vy * vy;
        // Seen nearly end on, the slab has no direction on screen: left and right then move it.
        slid = clamp(slid + (len > 0.16 ? (dx * vx + dy * vy) / len : dx), +el.min, +el.max);
        const v = Math.round(slid / +el.step) * +el.step;
        if (+el.value === v) return;
        el.value = v;
        if (el.nextElementSibling) el.nextElementSibling.value = v;
        show(); draw(); tell(el);
      },
      end() { tell(input('offset'), true); },
    };

    function load() {
      const ask = ++loading;
      getJson('/exploration/scene.json?' + new URLSearchParams(new FormData(form))).then((d) => {
        if (ask !== loading) return;
        stop();
        D = d;
        const max = mining() ? D.pit.years.length : D.holes.length;
        when.max = max;
        if (+when.value > max) when.value = max;
        if (first) {
          mid = [D.ellipsoid.centre[0], D.ellipsoid.centre[1], D.ellipsoid.centre[2] - 60]; scene = me; first = false;
          if (arrived) {
            const t = local([under[0], under[1], groundAt(...under) - 70]);
            home({ yaw: -0.3, pitch: 1.45, dist: 2600, t });
            fly({ yaw: -0.3, pitch: 0.4, dist: 950, t });
          } else home({ yaw: -0.3, pitch: 0.36, dist: 1200, t: [0, 0, 10] });
        }
        marks();
        rebuild(3);
      }).catch(fail);
    }

    function stop() { if (!timer) return; clearInterval(timer); timer = 0; $('#play').textContent = 'Play'; }
    function play() {
      if (timer) { stop(); rebuild(3); return; }
      if (+when.value >= +when.max) when.value = 0;
      $('#play').textContent = 'Pause';
      rebuild(2);
      timer = setInterval(() => {
        when.value = +when.value + 1;
        const done = +when.value >= +when.max;
        if (done) stop();
        rebuild(done ? 3 : 2);
      }, mining() ? 900 : 450);
    }

    const me = {
      meshes: () => [m.core, m.holes, m.next, m.plan, m.programme, m.grid, m.ellipsoid, m.pit, m.middle, m.outer, m.surface],
      tip(x, y) {
        if (!D) return null;
        const b = D.blocks, slab = me.slab;
        const inSlab = (p) => !slab || Math.abs(p[0] * slab[0] + p[1] * slab[1] - slab[2]) <= slab[3];
        if (wanted('holes')) {
          const drilled = mining() ? D.holes.length : +when.value;
          const samples = D.holes.filter((h) => h.order < drilled).flatMap((h) => h.assays.map((a) => ({ h, g: a[6], p: local([(a[0] + a[3]) / 2, (a[1] + a[4]) / 2, (a[2] + a[5]) / 2]) }))).filter((s) => s.g >= 0.3 && inSlab(s.p));
          const hit = nearest(samples, (s) => s.p, x, y, 7);
          if (hit) return `<b>Hole ${esc(hit.h.id)}: ${hit.g.toFixed(2)} g/t</b><br>a drilled sample, hole ${hit.h.order + 1} of ${D.holes.length}`;
        }
        if (!wanted('body')) return null;
        const i = nearest(shown.filter((i) => inSlab(local(centre(b.idx[i])))), (i) => local(centre(b.idx[i])), x, y, 9);
        if (i === null) return null;
        const p = centre(b.idx[i]);
        return `<b>${b.grade[i].toFixed(2)} g/t estimated</b><br>block at ${Math.round(p[0])} E ${Math.round(p[1])} N, ${Math.round(p[2])} m<br>by ${esc(D.method)}${b.pass[i] ? ', search pass ' + b.pass[i] : ''}<br>` +
          (b.year[i] === null ? 'outside the pit' : `mined in year ${b.year[i] + 1} (shell at ${Math.round(D.pit.shells[b.shell[i]] * 100)}% of the price)`) +
          (b.stage[i] === null ? '' : `<br>first reached by hole ${esc(D.holes[b.stage[i]].id)}`);
      },
      // A click on the ground moves the planned hole there.
      click(x, y) {
        if (!D) return;
        const c = nearest(Array.from(D.ground.keys()), (c) => local(column(c)), x, y, 24);
        if (c === null) return;
        const p = column(c), east = form.querySelector('[name=x]');
        east.value = Math.round(p[0]);
        form.querySelector('[name=y]').value = Math.round(p[1]);
        east.dispatchEvent(new Event('input', { bubbles: true }));
        predicting();
      },
    };

    let wait = 0;
    form.addEventListener('input', (e) => {
      const n = e.target.name;
      if (e.target === when) { e.stopPropagation(); stop(); if (D) rebuild(2); return; }
      if (n === 'offset' || n === 'width') show();
      else if (!dragging && /^(cutoff|price|pcost|mcost|prec|slope|rate|density|pid|x|y|az|dip|len)$/.test(n || '')) { clearTimeout(wait); wait = setTimeout(load, 250); }
    });
    form.addEventListener('change', (e) => {
      if (e.target === when) { e.stopPropagation(); if (D) rebuild(3); return; }
      if (e.target.dataset.show) {
        e.stopPropagation(); show(); draw();
        // Face the slab square on, and go back when it is taken away.
        if (e.target.dataset.show === 'slice' && D) fly({ yaw: e.target.checked ? Math.atan2(-D.section.sx, D.section.sy) : -0.3, pitch: e.target.checked ? 0.15 : 0.36, dist: cam.dist, t: cam.t });
      } else if (e.target.name === 'mode') {
        e.stopPropagation(); stop();
        if (!D) return;
        const mine = e.target.value === 'mine';
        when.max = mine ? D.pit.years.length : D.holes.length;
        when.value = mine ? 0 : D.holes.length;
        rebuild(3);
        fly({ yaw: cam.yaw, pitch: mine ? 0.72 : 0.36, dist: cam.dist, t: cam.t });
      } else if (e.target.name === 'est') load();
    });
    document.addEventListener('click', (e) => {
      const b = e.target.closest('[data-cut]');
      if (!b) return;
      const cut = form.querySelector('[name=cutoff]');
      cut.value = b.dataset.cut;
      cut.dispatchEvent(new Event('input', { bubbles: true }));
    });
    $('#play').addEventListener('click', () => D && play());
    load();
  }

  // ====================================================================
  // Real drill holes: where each went, where it hit gold, what was planned.
  // ====================================================================
  function holes(D, picture) {
    const up = (p) => [p[0], p[1], p[2] * D.tall];
    const half = (s) => up(lerp(s.a, s.b, 0.5));
    const gold = (g) => hex(g >= 3 ? '#ff2d78' : g >= 1 ? '#ff7a00' : '#ffd02a');
    const drawn = T(), caps = T(), plan = T();
    for (const h of D.holes) {
      tube(drawn, up(h.a), up(h.b), 3, hex('#a9bbee'), 6);
      tube(caps, up(h.a), add(up(h.a), [0, 0, 12]), 6, hex('#ffffff'), 10);
    }
    for (const [a, b] of D.planned) tube(plan, up(a), up(b), 2, hex('#7c88b8'), 5);
    // The ground wearing the satellite picture, shaded as if lit from the
    // north-west, with its contour lines. Holes and gold are drawn over it.
    const G = D.ground, land = T(), lines = T();
    const z = (i, j) => G.z[clamp(j, 0, G.ny - 1) * G.nx + clamp(i, 0, G.nx - 1)];
    const slope = (i, j) => norm([-(z(i + 1, j) - z(i - 1, j)) * D.tall / (2 * G.step), -(z(i, j + 1) - z(i, j - 1)) * D.tall / (2 * G.step), 1]);
    const shade = (i, j) => clamp(0.35 + dot(slope(i, j), norm([-1, 1, 1.2])), 0.7, 1.08);
    // One corner at the middle of each picture pixel. Its height lies on the
    // same two triangles of the height cell that the contour lines are cut from.
    const fine = G.step / 10, wide = picture.width, deep = picture.height;
    const corner = (a, b) => {
      const x = (a + 0.5) / fine, y = (b + 0.5) / fine;
      const i = Math.min(Math.floor(x), G.nx - 2), j = Math.min(Math.floor(y), G.ny - 2), u = x - i, v = y - j;
      const h = v <= u ? z(i, j) + u * (z(i + 1, j) - z(i, j)) + v * (z(i + 1, j + 1) - z(i + 1, j))
        : z(i, j) + v * (z(i, j + 1) - z(i, j)) + u * (z(i + 1, j + 1) - z(i, j + 1));
      const lit = (shade(i, j) * (1 - u) + shade(i + 1, j) * u) * (1 - v) + (shade(i, j + 1) * (1 - u) + shade(i + 1, j + 1) * u) * v;
      // The picture's first row is the north.
      const at = ((deep - 1 - b) * wide + a) * 4;
      return [[G.x0 + x * G.step, G.y0 + y * G.step, h * D.tall], [0, 1, 2].map((k) => Math.min((picture.data[at + k] / 255) ** 0.88 * lit, 1))];
    };
    const corners = [];
    for (let b = 0; b < deep; b++) for (let a = 0; a < wide; a++) corners.push(corner(a, b));
    for (let b = 0; b < deep - 1; b++) for (let a = 0; a < wide - 1; a++) {
      const k = b * wide + a;
      for (const at of [k, k + 1, k + wide + 1, k, k + wide + 1, k + wide]) push(land, corners[at][0], [0, 0, 1], corners[at][1]);
    }
    for (let j = 0; j < G.ny - 1; j++) for (let i = 0; i < G.nx - 1; i++) {
      const q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]];
      for (const tri of [[0, 1, 2], [0, 2, 3]]) {
        const v = tri.map((k) => q[k]);
        const h = v.map(([a, b]) => z(a, b) + G.base), p = v.map(([a, b]) => [G.x0 + a * G.step, G.y0 + b * G.step, z(a, b) * D.tall]);
        for (let level = Math.ceil(Math.min(...h) / G.contour) * G.contour; level <= Math.max(...h); level += G.contour) {
          const cross2 = [];
          for (const [a, b] of [[0, 1], [1, 2], [2, 0]]) {
            if ((h[a] < level) !== (h[b] < level)) cross2.push(add(lerp(p[a], p[b], (level - h[a]) / (h[b] - h[a])), [0, 0, 2]));
          }
          const bold = level % (G.contour * 5) === 0;
          if (cross2.length === 2) tube(lines, cross2[0], cross2[1], bold ? 2.2 : 1, hex(bold ? '#ffffff' : '#cfe6d8'), 4);
        }
      }
    }
    const bar = T();
    tube(bar, add(up(D.scale.from), [0, 0, 12]), add(up(D.scale.to), [0, 0, 12]), 8, hex('#ffffff'), 8);
    const m = { land: mesh(land, { flat: 1 }), lines: mesh(lines, { a: 0.28, flat: 1 }), bar: mesh(bar, { flat: 1, over: true }),
      drawn: mesh(drawn, { over: true }), caps: mesh(caps, { flat: 1, over: true }), hits: null, plan: mesh(plan, { a: 0.4, over: true }) };
    let rich = D.hits;
    const paint = () => {
      const t = T();
      for (const x of rich) tube(t, up(x.a), up(x.b), 11 + Math.min(x.au, 6) * 1.5, gold(x.au), 10);
      free(m.hits); m.hits = mesh(t, { over: true }); draw();
    };
    const words = (t) => `<b>${esc(t[0])}</b><br>${esc(t[1])}`;
    scene = {
      meshes: () => Object.values(m),
      tip(x, y) {
        const hit = nearest(rich, half, x, y, 12) || nearest(D.holes, (h) => up(h.a), x, y, 10);
        return hit ? words(hit.tip) : null;
      },
    };
    document.querySelectorAll('input[name=min]').forEach((r) => r.addEventListener('change', () => {
      rich = D.hits.filter((x) => x.au >= +r.value);
      $('#hitsay').textContent = r.dataset.say;
      paint();
    }));
    const planned = $('[data-show=planned]');
    planned.addEventListener('change', () => { m.plan.on = planned.checked; draw(); });
    m.plan.on = planned.checked;
    const mid = lerp(D.scale.from, D.scale.to, 0.5);
    pins(D.labels.map((l) => ({ at: up(l.at), text: l.text, bg: l.text === 'North' ? '#ffffff' : '#10203a', fg: l.text === 'North' ? '#10203a' : '#ffffff' }))
      .concat({ at: add(up(mid), [0, 0, 30]), text: D.scale.text, bg: '#ffffff', fg: '#10203a' }));
    home({ yaw: 1.15, pitch: 0.7, dist: 4100, t: [0, -690, 250] });
    paint();
  }

  const view = root.dataset.view;
  // A picture's pixels, so the ground's corners can take their colours from it.
  const pixels = async (src) => {
    const img = new Image();
    img.src = src;
    await img.decode();
    const c = Object.assign(document.createElement('canvas'), { width: img.width, height: img.height });
    const pen = c.getContext('2d');
    pen.drawImage(img, 0, 0);
    return pen.getImageData(0, 0, img.width, img.height);
  };
  if (view === 'holes') getJson('/exploration/holes.json').then(async (d) => holes(d, await pixels(d.ground.picture))).catch(fail);
  if (view === 'malaysia') getJson('/discovery/peninsula.json').then((d) => { scene = malaysia(d); draw(); }).catch(fail);
  if (view === 'tenement') tenement();
  if (view === 'deposit') deposit();
})();
