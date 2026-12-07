// The 3-D scenes of the Discovery and Exploration screens. This file draws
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
precision highp float;in vec3 vn,vc,vp;in float vq;uniform float a,best,flatc,glass;uniform vec3 eye;out vec4 o;
void main(){vec3 N=normalize(vn);if(!gl_FrontFacing)N=-N;
float sun=max(dot(N,normalize(vec3(-.45,-.35,.82))),0.),sky=.5+.5*N.z;
vec3 c=vc*mix(.74+.34*sun+.08*sky,1.,flatc);float al=a;
if(vq>=0.&&vq>best){float g=dot(c,vec3(.3,.6,.1));c=mix(vec3(g),vec3(.9,.92,.95),.7);}
if(glass>0.){float f=pow(1.-abs(dot(N,normalize(eye-vp))),2.);al=clamp(a*(.45+2.6*f),0.,1.);c=vc*(.92+.3*sun)+f*.25;}
o=vec4(min(c,1.)*al,al);}`));
  gl.linkProgram(prog); gl.useProgram(prog);
  const U = {};
  for (const k of ['M', 'a', 'best', 'flatc', 'glass', 'eye']) U[k] = gl.getUniformLocation(prog, k);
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
    gl.uniform1f(U.best, scene.best === undefined ? 1 : scene.best);
    // Solid first; see-through after, without writing depth.
    const list = scene.meshes().filter((m) => m && m.on);
    for (const m of list.filter((m) => m.a >= 1).concat(list.filter((m) => m.a < 1))) {
      gl.depthMask(m.a >= 1);
      gl.uniform1f(U.a, m.a); gl.uniform1f(U.flatc, m.flat); gl.uniform1f(U.glass, m.glass);
      gl.bindVertexArray(m.vao);
      gl.drawArrays(m.lines ? gl.LINES : gl.TRIANGLES, 0, m.count);
    }
    gl.depthMask(true);
    for (const p of pinList) {
      const s = project(p.at);
      p.el.style.display = s ? '' : 'none';
      if (s) p.el.style.transform = `translate(${s[0]}px,${s[1]}px) translate(-50%,-110%)`;
    }
  }
  let pinList = [];
  // {at, text, bg, fg, go?}
  function pins(list) {
    pinsEl.textContent = '';
    pinList = list.map((p) => {
      const el = document.createElement(p.go ? 'button' : 'div');
      el.className = 'pin'; el.textContent = p.text; el.style.background = p.bg; el.style.color = p.fg || '#fff';
      if (p.go) { el.type = 'button'; el.onclick = p.go; }
      pinsEl.appendChild(el);
      return { el, at: p.at };
    });
    draw();
  }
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
    drag = { x: e.clientX, y: e.clientY, pan: e.button === 2 || e.shiftKey, moved: 0 };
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
      const s = cam.dist / cv.clientHeight * 0.7, c = Math.cos(cam.yaw), n = Math.sin(cam.yaw);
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
  cv.addEventListener('wheel', (e) => { e.preventDefault(); cancelAnimationFrame(anim); cam.dist = clamp(cam.dist * Math.exp(e.deltaY * 0.001), 60, 14000); draw(); }, { passive: false });
  cv.addEventListener('keydown', (e) => {
    const k = { ArrowLeft: ['yaw', 0.12], ArrowRight: ['yaw', -0.12], ArrowUp: ['pitch', 0.08], ArrowDown: ['pitch', -0.08] }[e.key];
    if (k) cam[k[0]] = k[0] === 'pitch' ? clamp(cam.pitch + k[1], 0.08, 1.5) : cam.yaw + k[1];
    else if (e.key === '+' || e.key === '=') cam.dist *= 0.85;
    else if (e.key === '-') cam.dist *= 1.18;
    else return;
    e.preventDefault(); draw();
  });
  window.addEventListener('resize', draw);

  const getJson = (url) => fetch(url).then((r) => { if (!r.ok) throw new Error(r.status); return r.json(); });
  const fail = () => cv.insertAdjacentHTML('afterend', '<p class="nogl">The 3-D data did not load. Reload the page.</p>');

  // ====================================================================
  // Malaysia: real elevation, coloured by the model's rank.
  // ====================================================================
  const RANK = [[0.012, '#8e0063'], [0.035, '#e8283f'], [0.075, '#ff8a00'], [0.15, '#ffd21f'], [0.3, '#8fd39a'], [0.6, '#e9e4d6']];
  const SPREAD = [[0, '#2436a8'], [0.35, '#2fb6c9'], [0.65, '#ffd21f'], [1, '#e8283f']];
  const OUTSIDE = hex('#9aa4b8');
  const pct = (r) => (r < 0.01 ? 'top 1%' : 'top ' + Math.ceil(r * 100) + '%');

  function malaysia(D) {
    const { nx, ny, lon0, lat1, cell } = D.grid;
    const KX = 111.32 * Math.cos(4 * Math.PI / 180), KY = 110.57, ZX = 0.028; // km per m of height: 28x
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
    const H = smooth((c) => c[2]);
    const R = smooth((c) => Math.log(Math.max(c[3], 1e-4))).map(Math.exp);
    const S = smooth((c) => c[4] || 0);
    const sdMax = D.sd_max || 1;
    const z = (i, j) => { const m = i >= 0 && j >= 0 && i < nx && j < ny ? at[j * nx + i] : -1; return m < 0 ? 0 : H[m] * ZX + 1.2; };
    const xyz = (k) => { const c = D.cells[k], p = toKm(lon0 + (c[0] + 0.5) * cell, lat1 - (c[1] + 0.5) * cell); return [p[0], p[1], H[k] * ZX + 1.2]; };
    const zAt = (lon, lat) => z(Math.floor((lon - lon0) / cell), Math.floor((lat1 - lat) / cell));

    let land = null;
    function terrain(spread) {
      free(land);
      const t = T();
      const vert = (i, j) => { const p = toKm(lon0 + (i + 0.5) * cell, lat1 - (j + 0.5) * cell); return [p[0], p[1], z(i, j)]; };
      for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
        const q = [[i, j], [i, j + 1], [i + 1, j + 1], [i + 1, j]];
        const ks = q.map(([a, b]) => at[b * nx + a]);
        const first = ks.find((k) => k >= 0);
        if (first === undefined || ks.filter((k) => k >= 0).length < 3) continue;
        for (const v of [0, 1, 2, 0, 2, 3]) {
          const [a, b] = q[v], k = ks[v] >= 0 ? ks[v] : first;
          const n = norm([-(z(a + 1, b) - z(a - 1, b)) / (2 * cell * KX), (z(a, b + 1) - z(a, b - 1)) / (2 * cell * KY), 1]);
          const c = D.cells[k], known = c[5] === 1 && (!spread || c[4] !== null);
          push(t, vert(a, b), n, !known ? OUTSIDE : spread ? ramp(SPREAD, S[k] / sdMax) : ramp(RANK, R[k]));
          t.q.push(known && !spread ? R[k] : -1);
        }
      }
      land = mesh(t, {});
    }
    terrain(false);

    const marks = T();
    const stick = (lon, lat, h, col, r) => {
      const p = toKm(lon, lat), base = zAt(lon, lat);
      tube(marks, [p[0], p[1], base], [p[0], p[1], base + h], r * 0.35, hex('#10203a'), 8);
      tube(marks, [p[0], p[1], base + h], [p[0], p[1], base + h + r * 2.2], r, hex(col), 16);
      return [p[0], p[1], base + h + r * 2.2];
    };
    const sites = D.sites.map((s) => ({ s, p: stick(s.lon, s.lat, 9, '#10203a', 2.6), test: false }))
      .concat(D.east_sites.map((s) => ({ s, p: stick(s.lon, s.lat, 9, '#ffffff', 2.8), test: true })));
    const views = {
      peninsula: { yaw: 0.3, pitch: 0.9, dist: 1160, t: [25, -45, 0] },
      borneo: { yaw: 0, pitch: 0.95, dist: 1900, t: [...toKm(114.6, 3.9), 0] },
    };
    const goTo = (p) => fly({ yaw: cam.yaw, pitch: 0.75, dist: 260, t: [p[0], p[1], 0] });
    const leads = D.leads.map((l, k) => ({ l, k, p: stick(l.lon, l.lat, 24, '#1757ff', 3.4) }));
    const target = stick(D.target.lon, D.target.lat, 52, '#e8283f', 5);
    const markMesh = mesh(marks, {});
    pins(leads.map((x) => ({ at: x.p, text: 'Lead ' + (x.k + 1), bg: '#1757ff', go: () => goTo(x.p) }))
      .concat([{ at: target, text: 'Test here first', bg: '#e8283f', go: () => goTo(target) }]));

    const me = {
      best: 1,
      meshes: () => [land, markMesh],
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
          (c[5] ? (c[4] === null ? '' : `<br>moves ±${Math.round(c[4] * 100)}% when the sites are redrawn`) : '<br>unlike any ground the model learned from');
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
      terrain(spread);
      $('#key-rank').hidden = spread; $('#key-sd').hidden = !spread;
      best.disabled = spread;
      draw();
    }));
    document.querySelectorAll('[data-fly]').forEach((b) => b.addEventListener('click', () => fly(views[b.dataset.fly])));
    home(views.peninsula);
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
    const flyTo = (k) => { const t = D.targets[k]; fly({ yaw: cam.yaw, pitch: 0.75, dist: 2600, t: local(t.x, t.y) }); };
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
          D.layers.map((l) => `${esc(l.label)}: ${l.values[c].toFixed(2)}`).join('<br>');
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

  const view = root.dataset.view;
  if (view === 'malaysia') getJson('/discovery/peninsula.json').then((d) => { scene = malaysia(d); draw(); }).catch(fail);
  if (view === 'tenement') tenement();
})();
