// Mine Deck stage: the renderer every 3-D view shares. Plain WebGL 1, no
// libraries. Physically motivated shading (linear light, Schlick Fresnel,
// normalised Blinn–Phong, sky reflections for metal), a sun with soft
// shadow maps, a golden-hour sky with aerial haze, filmic tone mapping,
// additive glow sprites, and a camera that glides rather than jumps.
// Scenes add meshes; the numbers they draw come from the server.
(function () {
  'use strict';

  // ---------- small maths ----------
  function persp(fov, asp, n, f) {
    var t = 1 / Math.tan(fov / 2), nf = 1 / (n - f);
    return [t / asp, 0, 0, 0, 0, t, 0, 0, 0, 0, (f + n) * nf, -1, 0, 0, 2 * f * n * nf, 0];
  }
  function ortho(l, r, b, t, n, f) {
    return [2 / (r - l), 0, 0, 0, 0, 2 / (t - b), 0, 0, 0, 0, -2 / (f - n), 0, -(r + l) / (r - l), -(t + b) / (t - b), -(f + n) / (f - n), 1];
  }
  function lookAt(e, c, u) {
    var z = norm(sub(e, c)), x = norm(cross(u, z)), y = cross(z, x);
    return [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, e), -dot(y, e), -dot(z, e), 1];
  }
  function mul(a, b) {
    var o = new Array(16);
    for (var i = 0; i < 4; i++) for (var j = 0; j < 4; j++) { var s = 0; for (var k = 0; k < 4; k++) s += a[k * 4 + j] * b[i * 4 + k]; o[i * 4 + j] = s; }
    return o;
  }
  function inv(a) {
    var o = new Array(16);
    var b00 = a[0] * a[5] - a[1] * a[4], b01 = a[0] * a[6] - a[2] * a[4], b02 = a[0] * a[7] - a[3] * a[4],
      b03 = a[1] * a[6] - a[2] * a[5], b04 = a[1] * a[7] - a[3] * a[5], b05 = a[2] * a[7] - a[3] * a[6],
      b06 = a[8] * a[13] - a[9] * a[12], b07 = a[8] * a[14] - a[10] * a[12], b08 = a[8] * a[15] - a[11] * a[12],
      b09 = a[9] * a[14] - a[10] * a[13], b10 = a[9] * a[15] - a[11] * a[13], b11 = a[10] * a[15] - a[11] * a[14];
    var d = 1 / (b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06);
    o[0] = (a[5] * b11 - a[6] * b10 + a[7] * b09) * d; o[1] = (a[2] * b10 - a[1] * b11 - a[3] * b09) * d;
    o[2] = (a[13] * b05 - a[14] * b04 + a[15] * b03) * d; o[3] = (a[10] * b04 - a[9] * b05 - a[11] * b03) * d;
    o[4] = (a[6] * b08 - a[4] * b11 - a[7] * b07) * d; o[5] = (a[0] * b11 - a[2] * b08 + a[3] * b07) * d;
    o[6] = (a[14] * b02 - a[12] * b05 - a[15] * b01) * d; o[7] = (a[8] * b05 - a[10] * b02 + a[11] * b01) * d;
    o[8] = (a[4] * b10 - a[5] * b08 + a[7] * b06) * d; o[9] = (a[1] * b08 - a[0] * b10 - a[3] * b06) * d;
    o[10] = (a[12] * b04 - a[13] * b02 + a[15] * b00) * d; o[11] = (a[9] * b02 - a[8] * b04 - a[11] * b00) * d;
    o[12] = (a[5] * b07 - a[4] * b09 - a[6] * b06) * d; o[13] = (a[0] * b09 - a[1] * b07 + a[2] * b06) * d;
    o[14] = (a[13] * b01 - a[12] * b03 - a[14] * b00) * d; o[15] = (a[8] * b03 - a[9] * b01 + a[10] * b00) * d;
    return o;
  }
  function xf(m, v) {
    var w = m[3] * v[0] + m[7] * v[1] + m[11] * v[2] + m[15];
    return [(m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12]) / w, (m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13]) / w, (m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14]) / w];
  }
  function sub(a, b) { return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; }
  function add(a, b) { return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]; }
  function scl(a, s) { return [a[0] * s, a[1] * s, a[2] * s]; }
  function dot(a, b) { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
  function cross(a, b) { return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]; }
  function norm(a) { var l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }
  function lerp(a, b, t) { return a + (b - a) * t; }
  function clamp(v, a, b) { return Math.max(a, Math.min(b, v)); }

  // ---------- one palette for every view ----------
  function hex(h) { return [parseInt(h.slice(1, 3), 16) / 255, parseInt(h.slice(3, 5), 16) / 255, parseInt(h.slice(5, 7), 16) / 255]; }
  function ramp(stops) {
    return function (t) {
      t = clamp(t, 0, 1);
      for (var i = 1; i < stops.length; i++) if (t <= stops[i][0]) {
        var a = stops[i - 1], b = stops[i], f = (t - a[0]) / (b[0] - a[0]);
        return [lerp(a[1][0], b[1][0], f), lerp(a[1][1], b[1][1], f), lerp(a[1][2], b[1][2], f)];
      }
      return stops[stops.length - 1][1];
    };
  }
  // Gold content, wherever it is shown: slate → bronze → gold → pale gold.
  var goldRamp = ramp([[0, hex('#3a4350')], [0.3, hex('#5c5446')], [0.5, hex('#8c6332')], [0.7, hex('#c58b2c')], [0.85, hex('#e8b84a')], [1, hex('#fff0b3')]]);
  var PAL = {
    gold: goldRamp,
    // g/t to the 0–1 position on the ramp (log scale, 0.1 → 0, 10 → 1).
    grade: function (g) { return goldRamp(clamp((Math.log10(Math.max(g, 0.01)) + 1) / 2, 0, 1)); },
    fail: hex('#ff5a4e'), warn: hex('#f0a83a'), action: hex('#5ad1e6'), neutral: hex('#8a939e'),
    canopy: [hex('#1f3320'), hex('#2a4228'), hex('#3a5230')], cleared: hex('#7a4a30'),
    laterite: hex('#8a4a2c'), saprolite: hex('#a27650'), rock: hex('#6a6259'), freshRock: hex('#4f504c'),
    steel: hex('#a7afb8'), paint: hex('#c9cdd1'), concrete: hex('#8f8b84'), rubber: hex('#25272a'), water: hex('#2e4a52'),
    hex: hex
  };

  // Value noise for natural variation.
  function hash(x, y) { var s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s); }
  function vnoise(x, y) {
    var xi = Math.floor(x), yi = Math.floor(y), xf = x - xi, yf = y - yi, u = xf * xf * (3 - 2 * xf), v = yf * yf * (3 - 2 * yf);
    return lerp(lerp(hash(xi, yi), hash(xi + 1, yi), u), lerp(hash(xi, yi + 1), hash(xi + 1, yi + 1), u), v);
  }
  function fbm(x, y) { var a = 0, f = 1, w = 0.5; for (var i = 0; i < 4; i++) { a += w * vnoise(x * f, y * f); f *= 2.1; w *= 0.5; } return a; }

  // ---------- shaders ----------
  var COMMON = 'uniform vec3 uZen;uniform vec3 uHor;uniform vec3 uGnd;uniform vec3 uSun;uniform vec3 uSunCol;' +
    'vec3 skyc(vec3 d){float h=d.z;vec3 c=h>0.0?mix(uHor,uZen,pow(clamp(h,0.0,1.0),0.55)):mix(uHor,uGnd,pow(clamp(-h,0.0,1.0),0.35));' +
    'float s=max(dot(d,uSun),0.0);return c+uSunCol*(pow(s,900.0)*6.0+pow(s,12.0)*0.12+pow(s,3.0)*0.04);}' +
    'vec3 aces(vec3 x){return clamp((x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14),0.0,1.0);}' +
    'vec3 outc(vec3 c){return pow(aces(c),vec3(1.0/2.2));}';

  var VS = 'attribute vec3 p;attribute vec3 n;attribute vec3 c;attribute float e;' +
    'uniform mat4 mvp;uniform mat4 lmvp;uniform float ex;uniform vec3 o;uniform float shOff;uniform vec3 eye;' +
    'varying vec3 vc;varying vec3 vn;varying vec3 vw;varying vec3 vq;varying vec4 vl;varying float ve;' +
    'void main(){vec3 q=p-o;q.z*=ex;vec3 nn=n;nn.z/=max(ex,0.0001);vw=p;vq=q;vc=c;ve=e;vn=nn;vl=lmvp*vec4(q+normalize(nn+vec3(0.0,0.0,1e-5))*shOff,1.0);gl_Position=mvp*vec4(q,1.0);}';

  var FS = 'precision highp float;' + COMMON +
    'varying vec3 vc;varying vec3 vn;varying vec3 vw;varying vec3 vq;varying vec4 vl;varying float ve;' +
    'uniform vec4 clip;uniform float lit;uniform float alpha;uniform float metal;uniform float rough;uniform float emis;uniform vec3 eye;' +
    'uniform vec4 mist;uniform vec3 o;uniform float ghost;uniform float fogd;uniform sampler2D sh;uniform float shOn;uniform float shTex;uniform float exposure;' +
    'float unpack(vec4 r){return dot(r,vec4(1.0,1.0/255.0,1.0/65025.0,1.0/16581375.0));}' +
    'float shadow(){if(shOn<0.5)return 1.0;vec3 s=vl.xyz/vl.w*0.5+0.5;if(s.x<0.0||s.x>1.0||s.y<0.0||s.y>1.0||s.z>1.0)return 1.0;' +
    'float t=0.0;for(int i=-1;i<=1;i++)for(int j=-1;j<=1;j++){float d=unpack(texture2D(sh,s.xy+vec2(float(i),float(j))/shTex));t+=s.z-0.0006>d?0.0:1.0;}return t/9.0;}' +
    'uniform float tex;bool e0(vec3 c){return c.g>c.r*1.02;}' +
    'float h2(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}' +
    'float vn2(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x),f.y);}' +
    'vec2 h22(vec2 p){p=vec2(dot(p,vec2(127.1,311.7)),dot(p,vec2(269.5,183.3)));return fract(sin(p)*43758.5453);}' +
    // Tree crowns: cellular noise, one cell a crown, dark gaps between.
    'vec3 cellc(vec2 p){vec2 i=floor(p),f=fract(p);float m=8.0,m2=8.0,id=0.0;for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec2 g=vec2(float(x),float(y));vec2 h=h22(i+g);vec2 r=g+h*0.85+0.075-f;float d=dot(r,r)/(0.5+h.y);if(d<m){m2=m;m=d;id=h.x;}else if(d<m2)m2=d;}return vec3(m,m2,id);}' +
    // One layer of crowns: a dome per tree, dark gaps where crowns meet.
    'float layer(vec2 p,out float id){vec3 c=cellc(p);id=c.z;float dome=1.0-smoothstep(0.0,1.1,c.x);return dome*mix(0.45,1.0,smoothstep(0.0,0.7,c.y-c.x));}' +
    'float crowns(vec2 p,float d,out float id){float a=clamp(1.0-d/480.0,0.0,1.0),b=clamp(1.0-d/3000.0,0.0,1.0),c=clamp(1.0-d/9000.0,0.0,1.0);' +
    'vec2 w=p+vec2(vn2(p/23.0),vn2(p/23.0+9.1))*9.0;float i1=0.5,i2=0.5;float h=0.5;' +
    'if(a>0.0){float l1=layer(w/8.5,i1);h+=(l1*0.6-0.3+(i1-0.5)*0.35+(vn2(p/1.6)-0.5)*0.22)*a;}' +
    'if(b>0.0){float l2=layer(w/24.0+5.3,i2);h+=(l2*0.3-0.13+(i2-0.5)*0.2)*b*a*smoothstep(0.35,0.7,vn2(p/60.0+2.0));}' +
    'id=mix(0.5,i1,a);return h+(vn2(p/140.0)-0.5)*0.4*c+(vn2(p/45.0)-0.5)*0.25*b;}' +
    'void main(){if(clip.w>0.5&&abs(dot(vw.xy,clip.xy)-clip.z)>clip.w)discard;' +
    'vec3 alb=pow(vc,vec3(2.2));vec3 bump=vec3(0.0);float gr=tex>2.5&&tex<4.5?smoothstep(0.008,0.045,vc.g-max(vc.r,vc.b)):(tex>0.5&&tex<1.5?1.0:0.0);' +
    'float dd=length(eye-vq);if(gr>0.0){vec2 p=vw.xy;float id,id2;float c=crowns(p,dd,id);float gx=crowns(p+vec2(1.0,0.0),dd,id2)-c,gy=crowns(p+vec2(0.0,1.0),dd,id2)-c;' +
    'float hue=vn2(p/150.0+7.0)*0.6+id*0.4;vec3 ca=alb*(0.28+1.2*c*c)*mix(vec3(0.82,1.0,0.86),vec3(1.16,1.06,0.74),hue);alb=mix(alb,ca,gr);bump=vec3(-gx,-gy,0.0)*1.3*gr*clamp(1.0-dd/1500.0,0.15,1.0);}' +
    'if(tex>4.5){vec2 t=vec2(vn.y,-vn.x);float tl=length(t);vec2 d=tl>0.2?t/tl:vec2(1.0,0.0);float u=dot(vw.xy,d)*8.27;float fa=clamp(1.0-dd/140.0,0.0,1.0);' +
    'alb*=(1.0-0.13*fa*smoothstep(0.2,0.9,sin(u)))*(0.95+0.08*vn2(vw.xy/9.0+vw.z/5.0))*(1.0-0.1*smoothstep(0.6,0.95,vn2(vec2(dot(vw.xy,d)/1.5,vw.z/9.0))));bump+=vec3(d*cos(u)*0.25*fa,0.0);}' +
    'if(tex>1.5&&tex<4.5&&gr<1.0){float fa=clamp(1.0-dd/1500.0,0.0,1.0);float b=vn2(vec2((vw.x+vw.y)/11.0,vw.z/1.7))*0.6+vn2(vw.xy/3.0+vw.z)*0.4*fa;alb*=mix(0.72+0.5*mix(0.5,b,fa*0.7+0.3),1.0,gr);}' +
    'if(tex>3.5&&tex<4.5&&e0(vc)){float fa=clamp(1.0-dd/700.0,0.0,1.0);float l=vn2(vw.xy/0.9+vw.z*0.7)*0.55+vn2(vec2(vw.x-vw.z,vw.y+vw.z)/2.3)*0.45;' +
    'alb*=mix(1.0,0.3+1.25*l*l,fa)*mix(1.0,0.75+0.5*vn2(vw.xy/6.0+vw.z/4.0),fa);bump=(vec3(vn2(vw.xy/1.6),vn2(vw.yz/1.6+3.0),vn2(vw.zx/1.6+7.0))-0.5)*1.4*fa;}' +
    'vec3 V=normalize(eye-vq);float dist=length(eye-vq);vec3 col;' +
    'if(ghost>0.5){gl_FragColor=vec4(outc(alb*(0.7+ve*emis)*exposure),alpha);return;}' +
    'if(lit>0.5){vec3 N=normalize(normalize(vn)+bump);if(dot(N,V)<0.0)N=-N;vec3 L=uSun;vec3 H=normalize(L+V);' +
    'float nl=max(dot(N,L),0.0);float nh=max(dot(N,H),0.0);float nv=max(dot(N,V),0.001);' +
    'float r=clamp(rough,0.04,1.0);float a2=r*r*r*r;float shin=2.0/max(a2,0.0005)-2.0;' +
    'vec3 F0=mix(vec3(0.04),alb,metal);vec3 F=F0+(1.0-F0)*pow(1.0-nv,5.0);' +
    'float S=shadow();vec3 diff=alb*(1.0-metal)*nl*S*uSunCol;' +
    'vec3 spec=F0*pow(nh,shin)*(shin+8.0)/25.13*nl*S*uSunCol;' +
    'vec3 hemi=mix(uGnd*1.6,uZen*1.4+uHor*0.25,N.z*0.5+0.5);vec3 amb=alb*(1.0-metal)*hemi;' +
    'vec3 env=skyc(reflect(-V,N))*F*(1.0-r*0.85)*(metal>0.5?1.0:0.35);' +
    'col=diff+spec+amb+env+alb*ve*emis;}else{col=alb*(1.0+ve*emis);}' +
    'float f=1.0-exp(-pow(dist*fogd,1.6));col=mix(col,skyc(-V),clamp(f,0.0,0.92));' +
    // Valley mist: low ground fades into haze, more with distance.
    'if(mist.z>0.0){float mh=clamp((mist.x-vw.z)/mist.y,0.0,1.0)*smoothstep(mist.w,mist.w*1.7,length(vw.xy-o.xy));float md=1.0-exp(-dist/1400.0);col=mix(col,skyc(normalize(vec3(-V.xy,0.03)))*1.02,mh*md*mist.z);}' +
    'gl_FragColor=vec4(outc(col*exposure),alpha);}';

  var SVS = 'attribute vec3 p;uniform mat4 lmvp;uniform float ex;uniform vec3 o;void main(){vec3 q=p-o;q.z*=ex;gl_Position=lmvp*vec4(q,1.0);}';
  var SFS = 'precision highp float;vec4 pack(float d){vec4 r=fract(vec4(1.0,255.0,65025.0,16581375.0)*d);r-=r.yzww*vec4(1.0/255.0,1.0/255.0,1.0/255.0,0.0);return r;}' +
    'void main(){gl_FragColor=pack(gl_FragCoord.z);}';

  // Trees, instanced: a unit tree placed, turned and sized per instance.
  // ia = (x, y, ground z, turn), ib = (crown radius, height), ic = leaf colour.
  var TVS = 'attribute vec3 p;attribute vec3 n;attribute vec3 c;attribute float e;attribute vec4 ia;attribute vec4 ib;attribute vec3 ic;' +
    'uniform mat4 mvp;uniform mat4 lmvp;uniform float ex;uniform vec3 o;uniform float shOff;uniform vec3 eye;uniform vec3 tgt;uniform float cut;' +
    'varying vec3 vc;varying vec3 vn;varying vec3 vw;varying vec3 vq;varying vec4 vl;varying float ve;' +
    'void main(){float cs=cos(ia.w),sn=sin(ia.w);vec2 xy=vec2(cs*p.x-sn*p.y,sn*p.x+cs*p.y);vec2 nxy=vec2(cs*n.x-sn*n.y,sn*n.x+cs*n.y);' +
    'vec3 w=vec3(ia.xy+xy*ib.x,ia.z+p.z*ib.y);vec3 q=vec3(w.xy-o.xy,(ia.z-o.z)*ex+p.z*ib.y);vec3 nn=normalize(vec3(nxy/ib.x,n.z/ib.y));' +
    'vw=w;vq=q;vn=nn;ve=0.0;vc=e>0.5?ic*mix(0.5,1.15,clamp((p.z-0.5)/0.48,0.0,1.0)):c;vl=lmvp*vec4(q+nn*shOff,1.0);gl_Position=mvp*vec4(q,1.0);' +
    'vec3 qb=vec3(ia.xy-o.xy,(ia.z-o.z)*ex);vec4 tp=mvp*vec4(qb+vec3(0.0,0.0,ib.y),1.0);vec4 tg=mvp*vec4(tgt,1.0);' +
    // Cut away trees that stand right in front of the lens, or between it
    // and what it looks at (a tree whose top rises into the view of the target).
    'if(length(qb+vec3(0.0,0.0,ib.y*0.7)-eye)<ib.y*2.6+40.0||(tp.w<tg.w*cut&&tp.y/tp.w>tg.y/tg.w-0.4))gl_Position=vec4(0.0,0.0,2.0,1.0);}';
  var TSVS = 'attribute vec3 p;attribute vec4 ia;attribute vec4 ib;uniform mat4 lmvp;uniform float ex;uniform vec3 o;' +
    'void main(){float cs=cos(ia.w),sn=sin(ia.w);vec2 xy=vec2(cs*p.x-sn*p.y,sn*p.x+cs*p.y);gl_Position=lmvp*vec4(ia.xy+xy*ib.x-o.xy,(ia.z-o.z)*ex+p.z*ib.y,1.0);}';

  var BVS = 'attribute vec2 p;varying vec2 v;void main(){v=p;gl_Position=vec4(p,0.9999,1.0);}';
  var BFS = 'precision highp float;' + COMMON + 'varying vec2 v;uniform mat4 ivp;uniform vec3 eye;uniform float exposure;' +
    'void main(){vec4 a=ivp*vec4(v,1.0,1.0);vec3 d=normalize(a.xyz/a.w-eye);gl_FragColor=vec4(outc(skyc(d)*exposure),1.0);}';

  // Glow sprites: additive, soft, sized in world metres.
  var PVS = 'attribute vec3 p;attribute vec3 c;attribute float s;uniform mat4 mvp;uniform float ex;uniform vec3 o;uniform float px;varying vec3 vc;' +
    'void main(){vec3 q=p-o;q.z*=ex;vec4 h=mvp*vec4(q,1.0);gl_Position=h;gl_PointSize=clamp(s*px/h.w,1.5,160.0);vc=c;}';
  var PFS = 'precision mediump float;varying vec3 vc;uniform float gain;void main(){vec2 d=gl_PointCoord-0.5;float r=dot(d,d)*4.0;float a=exp(-r*3.2)*(1.0-r);' +
    'if(a<=0.0)discard;gl_FragColor=vec4(vc*a*gain,1.0);}';

  function program(gl, vs, fs) {
    var sh = function (t, s) { var o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(o)); return o; };
    var p = gl.createProgram(); gl.attachShader(p, sh(gl.VERTEX_SHADER, vs)); gl.attachShader(p, sh(gl.FRAGMENT_SHADER, fs)); gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) console.error(gl.getProgramInfoLog(p));
    var n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS), u = {}, a = {};
    for (var i = 0; i < n; i++) { var info = gl.getActiveUniform(p, i); u[info.name] = gl.getUniformLocation(p, info.name); }
    var na = gl.getProgramParameter(p, gl.ACTIVE_ATTRIBUTES);
    for (i = 0; i < na; i++) { var at = gl.getActiveAttrib(p, i); a[at.name] = gl.getAttribLocation(p, at.name); }
    return { p: p, u: u, a: a };
  }

  // ---------- the stage ----------
  function Stage(root) {
    this.root = root;
    var canvas = root.querySelector('canvas');
    var gl = canvas.getContext('webgl', { antialias: true, alpha: false, premultipliedAlpha: false }) || canvas.getContext('experimental-webgl');
    this.ok = !!gl;
    if (!gl) return;
    gl.getExtension('OES_element_index_uint'); gl.getExtension('OES_standard_derivatives');
    this.gl = gl; this.canvas = canvas;
    this.P = program(gl, VS, FS); this.S = program(gl, SVS, SFS);
    this.inst = gl.getExtension('ANGLE_instanced_arrays'); this.forests = {};
    if (this.inst) { this.T = program(gl, TVS, FS); this.TS = program(gl, TSVS, SFS); this.unitTree(); } this.B = program(gl, BVS, BFS); this.G = program(gl, PVS, PFS);
    this.quad = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, this.quad); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    this.zero = gl.createBuffer();
    // Shadow map.
    this.shSize = 2048;
    this.shTex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, this.shTex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, this.shSize, this.shSize, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    this.shFb = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, this.shFb);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.shTex, 0);
    var rb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, rb); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT16, this.shSize, this.shSize);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, rb);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.shDirty = true;

    this.meshes = {}; this.glows = {};
    this.origin = [0, 0, 0]; this.ex = 1; this.clip = [0, 1, 0, 0];
    // Camera: what we are at, and what we are heading to.
    this.cam = { yaw: -0.7, pitch: 0.5, dist: 1500, target: [0, 0, 0] };
    this.goal = { yaw: -0.7, pitch: 0.5, dist: 1500, target: [0, 0, 0] };
    this.bounds = [[-500, -500, -200], [500, 500, 200]];
    this.exposure = 1.0; this.shOff = 1.5;
    this.fog = 0.00028; this.mist = [0, 1, 0, 0];
    this.light('day');
    this.labels = [];
    this.hud = root.querySelector('.hud');
    this.onframe = null;
    this.bind();
    var self = this;
    var tick = function (t) { self.frame(t); requestAnimationFrame(tick); };
    requestAnimationFrame(tick);
  }

  // Light: a bright humid tropical day (pale haze, high sun from the west),
  // or golden hour (sun low and warm, long shadows).
  Stage.prototype.light = function (name) {
    var L = {
      day: { zen: [0.12, 0.25, 0.52], hor: [0.68, 0.72, 0.76], gnd: [0.06, 0.06, 0.05], sunCol: [3.3, 2.95, 2.45], az: 292, el: 34, exp: 1.0 },
      golden: { zen: [0.11, 0.16, 0.34], hor: [1.0, 0.62, 0.38], gnd: [0.06, 0.05, 0.04], sunCol: [4.2, 2.35, 1.1], az: 284, el: 11, exp: 1.25 }
    }[name];
    this.sky = { zen: L.zen, hor: L.hor, gnd: L.gnd, sunCol: L.sunCol }; this.exposure = L.exp;
    this.setSun(L.az, L.el);
  };
  Stage.prototype.setSun = function (azDeg, elDeg) {
    var a = azDeg * Math.PI / 180, e = elDeg * Math.PI / 180;
    this.sun = [Math.sin(a) * Math.cos(e), Math.cos(a) * Math.cos(e), Math.sin(e)];
    this.shDirty = true; this.dirty = true;
  };

  // Geometry: {p:[], n:[], c:[], e:[]} triangles, or lines {p:[], c:[]}.
  Stage.prototype.buf = function (a) { var gl = this.gl, b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(a), gl.STATIC_DRAW); return b; };

  Stage.prototype.mesh = function (name, tri, lines, opts) {
    var gl = this.gl, m = this.meshes[name] || {}, self = this;
    (m.bufs || []).forEach(function (b) { gl.deleteBuffer(b); });
    m.bufs = []; m.count = 0; m.lcount = 0; m.ib = null;
    if (tri && tri.p.length) {
      var nv = tri.p.length / 3;
      m.p = this.buf(tri.p); m.n = this.buf(tri.n); m.c = this.buf(tri.c); m.e = this.buf(tri.e && tri.e.length ? tri.e : new Array(nv).fill(0));
      m.count = nv; m.bufs.push(m.p, m.n, m.c, m.e);
      if (tri.i) { m.ib = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, m.ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, tri.i instanceof Uint32Array ? tri.i : new Uint32Array(tri.i), gl.STATIC_DRAW); m.icount = tri.i.length; m.bufs.push(m.ib); } else m.ib = null;
    }
    if (lines && lines.p.length) {
      var nl = lines.p.length / 3;
      m.lp = this.buf(lines.p); m.lc = this.buf(lines.c); m.ln = this.buf(new Array(lines.p.length).fill(0)); m.le = this.buf(new Array(nl).fill(0));
      m.lcount = nl; m.bufs.push(m.lp, m.lc, m.ln, m.le);
    }
    m.opts = Object.assign({ metal: 0, rough: 0.85, emis: 0, alpha: 1, shadow: true, lit: true }, opts || {});
    if (m.visible === undefined) m.visible = true;
    this.meshes[name] = m;
    if (m.opts.shadow) self.shDirty = true;
    this.dirty = true;
  };

  Stage.prototype.glow = function (name, pts, opts) {
    var gl = this.gl, g = this.glows[name] || {};
    (g.bufs || []).forEach(function (b) { gl.deleteBuffer(b); });
    g.bufs = []; g.count = pts.p.length / 3;
    if (g.count) { g.p = this.buf(pts.p); g.c = this.buf(pts.c); g.s = this.buf(pts.s); g.bufs.push(g.p, g.c, g.s); }
    g.gain = (opts && opts.gain) || 1;
    if (g.visible === undefined) g.visible = true;
    this.glows[name] = g; this.dirty = true;
  };

  Stage.prototype.show = function (name, on) {
    var m = this.meshes[name] || this.glows[name];
    if (m && m.visible !== on) { m.visible = on; this.dirty = true; if (this.meshes[name]) this.shDirty = true; }
  };

  // Frame the camera on a box, from a pleasing angle, gliding in.
  Stage.prototype.frameBox = function (lo, hi, opts) {
    opts = opts || {};
    this.origin = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2];
    this.bounds = [lo, hi];
    var span = Math.max(hi[0] - lo[0], hi[1] - lo[1], (hi[2] - lo[2]) * this.ex);
    this.goal = { yaw: opts.yaw === undefined ? -0.75 : opts.yaw, pitch: opts.pitch || 0.5, dist: span * (opts.zoom || 1.25), target: opts.target || [0, 0, 0] };
    if (opts.intro !== false) {
      this.cam = { yaw: this.goal.yaw - 1.1, pitch: Math.min(this.goal.pitch + 0.55, 1.35), dist: this.goal.dist * 2.6, target: this.goal.target.slice() };
      this.introT = 0;
    } else this.cam = JSON.parse(JSON.stringify(this.goal));
    this.home = JSON.parse(JSON.stringify(this.goal));
    this.shDirty = true; this.dirty = true;
  };

  Stage.prototype.matrices = function () {
    var w = this.canvas.clientWidth, h = this.canvas.clientHeight, c = this.cam, cp = Math.cos(c.pitch);
    var e = [c.target[0] + c.dist * cp * Math.sin(c.yaw), c.target[1] - c.dist * cp * Math.cos(c.yaw), c.target[2] + c.dist * Math.sin(c.pitch)];
    this.eye = e;
    var P = persp(0.75, w / Math.max(h, 1), Math.max(c.dist / 300, 0.5), c.dist * 30);
    this.M = mul(P, lookAt(e, c.target, [0, 0, 1]));
    // Sun's view of the scene bounds, for shadows.
    var lo = this.bounds[0], hi = this.bounds[1], o = this.origin, ex = this.ex;
    var cx = [(lo[0] + hi[0]) / 2 - o[0], (lo[1] + hi[1]) / 2 - o[1], ((lo[2] + hi[2]) / 2 - o[2]) * ex];
    var R = Math.hypot(hi[0] - lo[0], hi[1] - lo[1], (hi[2] - lo[2]) * ex) / 2 + 10;
    var up = Math.abs(this.sun[2]) > 0.95 ? [0, 1, 0] : [0, 0, 1];
    this.L = mul(ortho(-R, R, -R, R, 0.1, 4 * R), lookAt(add(cx, scl(this.sun, 2 * R)), cx, up));
  };

  Stage.prototype.uniformsSky = function (u) {
    var gl = this.gl, s = this.sky;
    gl.uniform3fv(u.uZen, s.zen); gl.uniform3fv(u.uHor, s.hor); gl.uniform3fv(u.uGnd, s.gnd); gl.uniform3fv(u.uSun, this.sun); gl.uniform3fv(u.uSunCol, s.sunCol);
  };

  Stage.prototype.attr = function (b, loc, size) {
    if (loc === undefined || loc < 0) return;
    var gl = this.gl; gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, size || 3, gl.FLOAT, false, 0, 0);
    this._en = this._en || {}; this._en[loc] = 1;
  };
  // Switch program, leaving no attribute array enabled from the last one.
  Stage.prototype.use = function (P) {
    var gl = this.gl, en = this._en || {};
    Object.keys(en).forEach(function (l) { gl.disableVertexAttribArray(+l); });
    this._en = {}; gl.useProgram(P.p);
  };

  // One unit tree: a trunk and a lumpy umbrella crown with two side lobes.
  Stage.prototype.unitTree = function () {
    var T = T0(), bark = [0.34, 0.3, 0.26];
    cylinder(T, [0, 0, 0], [0, 0, 0.66], 0.05, bark, 7, 0, false, 0.028);
    var blob = function (cx, cy, cz, rx, rz, lev) {
      icosphere(lev).forEach(function (t) {
        var V = t.map(function (d) { var k = 1 + 0.2 * (vnoise(d[0] * 2.3 + cx * 5 + 3, d[1] * 2.3 + d[2] * 1.7) - 0.5); return [cx + d[0] * rx * k, cy + d[1] * rx * k, cz + d[2] * rz * k]; });
        t.forEach(function (d, i) { var nn = norm([d[0] / rx, d[1] / rx, d[2] / rz]); T.p.push(V[i][0], V[i][1], V[i][2]); T.n.push(nn[0], nn[1], nn[2]); T.c.push(1, 1, 1); T.e.push(1); });
      });
    };
    blob(0, 0, 0.76, 1, 0.27, 1); blob(0.5, 0.25, 0.66, 0.6, 0.2, 0); blob(-0.35, -0.45, 0.68, 0.55, 0.2, 0); blob(-0.2, 0.5, 0.6, 0.5, 0.18, 0);
    var gl = this.gl;
    this.tree = { p: this.buf(T.p), n: this.buf(T.n), c: this.buf(T.c), e: this.buf(T.e), count: T.p.length / 3 };
  };
  // Upload a forest: list of {x, y, z, yaw, r, h, c}.
  Stage.prototype.trees = function (name, list) {
    if (!this.inst) return;
    var gl = this.gl, f = this.forests[name] || {}, n = list.length, A = new Float32Array(n * 4), B = new Float32Array(n * 4), C = new Float32Array(n * 3);
    (f.bufs || []).forEach(function (b) { gl.deleteBuffer(b); });
    list.forEach(function (t, i) { A[i * 4] = t.x; A[i * 4 + 1] = t.y; A[i * 4 + 2] = t.z; A[i * 4 + 3] = t.yaw; B[i * 4] = t.r; B[i * 4 + 1] = t.h; C[i * 3] = t.c[0]; C[i * 3 + 1] = t.c[1]; C[i * 3 + 2] = t.c[2]; });
    f.a = this.buf(A); f.b = this.buf(B); f.c = this.buf(C); f.bufs = [f.a, f.b, f.c]; f.n = n;
    if (f.visible === undefined) f.visible = true;
    this.forests[name] = f; this.shDirty = true; this.dirty = true;
  };
  Stage.prototype.drawForests = function (P, shadow) {
    var gl = this.gl, X = this.inst, self = this, t = this.tree;
    Object.keys(this.forests).forEach(function (k) {
      var f = self.forests[k]; if (!f.visible || !f.n) return;
      self.attr(t.p, P.a.p);
      if (!shadow) { self.attr(t.n, P.a.n); self.attr(t.c, P.a.c); self.attr(t.e, P.a.e, 1); self.attr(f.c, P.a.ic); X.vertexAttribDivisorANGLE(P.a.ic, 1); }
      self.attr(f.a, P.a.ia, 4); self.attr(f.b, P.a.ib, 4); X.vertexAttribDivisorANGLE(P.a.ia, 1); X.vertexAttribDivisorANGLE(P.a.ib, 1);
      X.drawArraysInstancedANGLE(gl.TRIANGLES, 0, t.count, f.n);
      X.vertexAttribDivisorANGLE(P.a.ia, 0); X.vertexAttribDivisorANGLE(P.a.ib, 0); if (!shadow) X.vertexAttribDivisorANGLE(P.a.ic, 0);
    });
  };

  Stage.prototype.drawTri = function (m) {
    var gl = this.gl;
    if (m.ib) { gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, m.ib); gl.drawElements(gl.TRIANGLES, m.icount, gl.UNSIGNED_INT, 0); } else gl.drawArrays(gl.TRIANGLES, 0, m.count);
  };

  Stage.prototype.render = function () {
    var gl = this.gl, c = this.canvas, dpr = Math.min(window.devicePixelRatio || 1, 2);
    var w = c.clientWidth * dpr | 0, h = c.clientHeight * dpr | 0;
    if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
    this.matrices();
    var names = Object.keys(this.meshes), self = this;
    // Shadow pass (only when something that casts has changed).
    if (this.shDirty) {
      var S = this.S;
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.shFb); gl.viewport(0, 0, this.shSize, this.shSize);
      gl.clearColor(1, 1, 1, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.enable(gl.DEPTH_TEST); gl.disable(gl.BLEND);
      self.use(S); gl.uniformMatrix4fv(S.u.lmvp, false, new Float32Array(this.L)); gl.uniform1f(S.u.ex, this.ex); gl.uniform3fv(S.u.o, this.origin);
      names.forEach(function (k) { var m = self.meshes[k]; if (!m.visible || !m.count || !m.opts.shadow || m.opts.alpha < 1) return; self.attr(m.p, S.a.p); self.drawTri(m); });
      if (this.inst && Object.keys(this.forests).length) { var TS = this.TS; self.use(TS); gl.uniformMatrix4fv(TS.u.lmvp, false, new Float32Array(this.L)); gl.uniform1f(TS.u.ex, this.ex); gl.uniform3fv(TS.u.o, this.origin); this.drawForests(TS, true); }
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      this.shDirty = false;
    }
    gl.viewport(0, 0, w, h);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    // Sky.
    var B = this.B; this.use(B); gl.disable(gl.DEPTH_TEST); gl.depthMask(false);
    this.uniformsSky(B.u); gl.uniformMatrix4fv(B.u.ivp, false, new Float32Array(inv(this.M))); gl.uniform3fv(B.u.eye, sub(this.eye, [0, 0, 0])); gl.uniform1f(B.u.exposure, this.exposure);
    this.attr(this.quad, B.a.p, 2); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.enable(gl.DEPTH_TEST); gl.depthMask(true);
    var common = function (u) {
      self.uniformsSky(u);
      gl.uniformMatrix4fv(u.mvp, false, new Float32Array(self.M)); gl.uniformMatrix4fv(u.lmvp, false, new Float32Array(self.L));
      gl.uniform1f(u.ex, self.ex); gl.uniform3fv(u.o, self.origin); gl.uniform4fv(u.clip, self.clip); gl.uniform3fv(u.eye, self.eye); if (u.tgt) { gl.uniform3fv(u.tgt, self.cam.target); gl.uniform1f(u.cut, self.cutaway || 0); }
      gl.uniform1f(u.fogd, self.fog); gl.uniform4fv(u.mist, self.mist); gl.uniform1f(u.ghost, 0); gl.uniform1f(u.shOff, self.shOff); gl.uniform1f(u.exposure, self.exposure); gl.uniform1f(u.shTex, self.shSize);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, self.shTex); gl.uniform1i(u.sh, 0);
    };
    if (this.inst && Object.keys(this.forests).length) {
      var TP = this.T; this.use(TP); common(TP.u); gl.disable(gl.BLEND); gl.disable(gl.CULL_FACE);
      gl.uniform1f(TP.u.alpha, 1); gl.uniform1f(TP.u.tex, 4); gl.uniform1f(TP.u.metal, 0); gl.uniform1f(TP.u.rough, 0.8); gl.uniform1f(TP.u.emis, 0); gl.uniform1f(TP.u.shOn, 1); gl.uniform1f(TP.u.lit, 1);
      this.drawForests(TP, false);
    }
    // Meshes: opaque first, then transparent far to near (by alpha as a proxy).
    var P = this.P, u = P.u; this.use(P);
    this.uniformsSky(u);
    gl.uniformMatrix4fv(u.mvp, false, new Float32Array(this.M)); gl.uniformMatrix4fv(u.lmvp, false, new Float32Array(this.L));
    gl.uniform1f(u.ex, this.ex); gl.uniform3fv(u.o, this.origin); gl.uniform4fv(u.clip, this.clip); gl.uniform3fv(u.eye, this.eye);
    gl.uniform1f(u.fogd, this.fog); gl.uniform4fv(u.mist, this.mist); gl.uniform1f(u.ghost, 0); gl.uniform1f(u.shOff, this.shOff); gl.uniform1f(u.exposure, this.exposure); gl.uniform1f(u.shTex, this.shSize);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.shTex); gl.uniform1i(u.sh, 0);
    names.sort(function (a, b) { var A = self.meshes[a].opts, B = self.meshes[b].opts; return (A.alpha < 1) - (B.alpha < 1) || (A.order || 0) - (B.order || 0); });
    names.forEach(function (k) {
      var m = self.meshes[k], o = m.opts;
      if (!m.visible) return;
      gl.uniform1f(u.alpha, o.alpha); gl.uniform1f(u.tex, o.tex || 0); gl.uniform1f(u.metal, o.metal); gl.uniform1f(u.rough, o.rough); gl.uniform1f(u.emis, o.emis);
      gl.uniform1f(u.shOn, o.receive === false ? 0 : 1);
      if (o.cull) gl.enable(gl.CULL_FACE); else gl.disable(gl.CULL_FACE);
      if (o.alpha < 1) { gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false); } else { gl.disable(gl.BLEND); gl.depthMask(true); }
      if (m.count) {
        gl.uniform1f(u.lit, o.lit ? 1 : 0);
        self.attr(m.p, P.a.p); self.attr(m.n, P.a.n); self.attr(m.c, P.a.c); self.attr(m.e, P.a.e, 1);
        self.drawTri(m);
      }
      if (m.lcount) {
        gl.uniform1f(u.lit, 0);
        self.attr(m.lp, P.a.p); self.attr(m.ln, P.a.n); self.attr(m.lc, P.a.c); self.attr(m.le, P.a.e, 1);
        gl.drawArrays(gl.LINES, 0, m.lcount);
      }
    });
    gl.disable(gl.CULL_FACE);
    // X-ray: what is hidden behind the ground shows faintly through it.
    gl.depthFunc(gl.GREATER); gl.depthMask(false); gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.uniform1f(u.ghost, 1); gl.uniform1f(u.tex, 0);
    names.forEach(function (k) {
      var m = self.meshes[k], o = m.opts;
      if (!m.visible || !o.xray) return;
      gl.uniform1f(u.alpha, o.xray); gl.uniform1f(u.emis, o.emis);
      if (m.count) { self.attr(m.p, P.a.p); self.attr(m.n, P.a.n); self.attr(m.c, P.a.c); self.attr(m.e, P.a.e, 1); self.drawTri(m); }
      if (m.lcount) { self.attr(m.lp, P.a.p); self.attr(m.ln, P.a.n); self.attr(m.lc, P.a.c); self.attr(m.le, P.a.e, 1); gl.drawArrays(gl.LINES, 0, m.lcount); }
    });
    gl.depthFunc(gl.LESS); gl.uniform1f(u.ghost, 0);
    // Glows, additive.
    var G = this.G; this.use(G); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.depthMask(false);
    gl.uniformMatrix4fv(G.u.mvp, false, new Float32Array(this.M)); gl.uniform1f(G.u.ex, this.ex); gl.uniform3fv(G.u.o, this.origin);
    gl.uniform1f(G.u.px, h / (2 * Math.tan(0.375)));
    Object.keys(this.glows).forEach(function (k) {
      var g = self.glows[k]; if (!g.visible || !g.count) return;
      gl.uniform1f(G.u.gain, g.gain);
      self.attr(g.p, G.a.p); self.attr(g.c, G.a.c); self.attr(g.s, G.a.s, 1);
      gl.drawArrays(gl.POINTS, 0, g.count);
    });
    gl.depthMask(true); gl.disable(gl.BLEND);
    this.placeLabels();
  };

  Stage.prototype.frame = function (t) {
    var dt = this.lastT ? Math.min((t - this.lastT) / 1000, 0.1) : 0.016; this.lastT = t;
    var c = this.cam, g = this.goal, moving = false;
    // Idle drift, until someone touches the view.
    if (!this.touched && this.spinOn && this.introT === undefined) { g.yaw += dt * 0.035; }
    var k = this.introT !== undefined ? 1 - Math.exp(-dt * 1.6) : 1 - Math.exp(-dt * 8);
    ['yaw', 'pitch', 'dist'].forEach(function (key) { var d = g[key] - c[key]; if (Math.abs(d) > 1e-4 * (key === 'dist' ? g.dist : 1)) { c[key] += d * k; moving = true; } else c[key] = g[key]; });
    for (var i = 0; i < 3; i++) { var d = g.target[i] - c.target[i]; if (Math.abs(d) > 0.01) { c.target[i] += d * k; moving = true; } else c.target[i] = g.target[i]; }
    if (this.introT !== undefined) { this.introT += dt; if (!moving || this.introT > 6) this.introT = undefined; }
    var anim = this.onframe ? this.onframe(dt, t) : false;
    if (moving || anim || this.dirty) { this.dirty = false; this.render(); }
  };

  Stage.prototype.project = function (p) {
    if (!this.M) return null;
    var q = [p[0] - this.origin[0], p[1] - this.origin[1], (p[2] - this.origin[2]) * this.ex];
    var s = xf(this.M, q);
    if (s[2] > 1 || s[2] < -1) return null;
    return [(s[0] + 1) / 2 * this.canvas.clientWidth, (1 - s[1]) / 2 * this.canvas.clientHeight];
  };

  Stage.prototype.label = function (text, at, cls) {
    var el = document.createElement('div'); el.className = 'lbl ' + (cls || ''); el.textContent = text;
    this.hud.appendChild(el);
    var l = { el: el, at: at, visible: true }; this.labels.push(l); this.dirty = true; return l;
  };
  Stage.prototype.clearLabels = function () { this.labels.forEach(function (l) { l.el.remove(); }); this.labels = []; };
  Stage.prototype.placeLabels = function () {
    for (var i = 0; i < this.labels.length; i++) {
      var l = this.labels[i], s = l.visible ? this.project(l.at) : null;
      if (!s) { l.el.style.display = 'none'; continue; }
      l.el.style.display = ''; l.el.style.transform = 'translate(' + Math.round(s[0]) + 'px,' + Math.round(s[1]) + 'px)';
    }
  };

  Stage.prototype.ray = function (sx, sy) {
    var w = this.canvas.clientWidth, h = this.canvas.clientHeight;
    var I = inv(this.M), x = sx / w * 2 - 1, y = 1 - sy / h * 2;
    var a = xf(I, [x, y, -1]), b = xf(I, [x, y, 1]), o = this.origin, ex = this.ex;
    var un = function (v) { return [v[0] + o[0], v[1] + o[1], v[2] / ex + o[2]]; };
    var A = un(a), Bp = un(b);
    return { o: A, d: norm(sub(Bp, A)) };
  };

  Stage.prototype.bind = function () {
    var self = this, c = this.canvas, drag = null, hoverPending = null;
    c.addEventListener('contextmenu', function (e) { e.preventDefault(); });
    c.addEventListener('pointerdown', function (e) {
      self.touched = true; self.introT = undefined;
      drag = { x: e.clientX, y: e.clientY, b: e.button, shift: e.shiftKey, moved: 0 }; c.setPointerCapture(e.pointerId);
    });
    c.addEventListener('pointermove', function (e) {
      var r = c.getBoundingClientRect();
      if (!drag) {
        if (self.onhover) {
          hoverPending = [e.clientX - r.left, e.clientY - r.top];
          if (!self._hraf) self._hraf = requestAnimationFrame(function () { self._hraf = 0; var h = hoverPending; self.onhover(self.ray(h[0], h[1]), h[0], h[1]); });
        }
        return;
      }
      var dx = e.clientX - drag.x, dy = e.clientY - drag.y; drag.x = e.clientX; drag.y = e.clientY; drag.moved += Math.abs(dx) + Math.abs(dy);
      var g = self.goal;
      if (drag.b === 2 || drag.shift) {
        var s = g.dist / c.clientHeight * 1.1, rr = [Math.cos(g.yaw), Math.sin(g.yaw), 0], f = [-Math.sin(g.yaw), Math.cos(g.yaw), 0];
        g.target = add(g.target, add(scl(rr, -dx * s), scl(f, dy * s)));
      } else { g.yaw -= dx * 0.005; g.pitch = clamp(g.pitch + dy * 0.004, 0.05, 1.45); }
    });
    c.addEventListener('pointerup', function (e) {
      if (drag && drag.moved < 4 && self.onpick) { var r = c.getBoundingClientRect(); self.onpick(self.ray(e.clientX - r.left, e.clientY - r.top), e.clientX - r.left, e.clientY - r.top); }
      drag = null;
    });
    c.addEventListener('pointerleave', function () { if (self.onleave) self.onleave(); });
    c.addEventListener('wheel', function (e) { e.preventDefault(); self.touched = true; self.introT = undefined; self.goal.dist = clamp(self.goal.dist * Math.exp(e.deltaY * 0.0012), 20, self.maxDist || 50000); }, { passive: false });
    c.addEventListener('dblclick', function () { if (self.home) { self.goal = JSON.parse(JSON.stringify(self.home)); } });
    window.addEventListener('resize', function () { self.dirty = true; });
  };

  // ---------- geometry ----------
  function T0() { return { p: [], n: [], c: [], e: [] }; }
  function tri(T, a, b, c, col, e, nrm) {
    var n = nrm || norm(cross(sub(b, a), sub(c, a)));
    [a, b, c].forEach(function (v) { T.p.push(v[0], v[1], v[2]); T.n.push(n[0], n[1], n[2]); T.c.push(col[0], col[1], col[2]); T.e.push(e || 0); });
  }
  function quad(T, a, b, c, d, col, e) { tri(T, a, b, c, col, e); tri(T, a, c, d, col, e); }
  // A quad with its own colour and normal at each corner (smooth ground).
  function quad4(T, P, N, C) {
    [0, 1, 2, 0, 2, 3].forEach(function (k) { T.p.push(P[k][0], P[k][1], P[k][2]); T.n.push(N[k][0], N[k][1], N[k][2]); T.c.push(C[k][0], C[k][1], C[k][2]); T.e.push(0); });
  }
  function box(T, x0, y0, z0, x1, y1, z1, col, e, skipBottom) {
    var v = [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]];
    quad(T, v[4], v[5], v[6], v[7], col, e);
    quad(T, v[0], v[1], v[5], v[4], col, e); quad(T, v[1], v[2], v[6], v[5], col, e); quad(T, v[2], v[3], v[7], v[6], col, e); quad(T, v[3], v[0], v[4], v[7], col, e);
    if (!skipBottom) quad(T, v[3], v[2], v[1], v[0], col, e);
  }
  // Cylinder between two points; smooth sides.
  function cylinder(T, a, b, r, col, seg, e, caps, r2) {
    seg = seg || 16; r2 = r2 === undefined ? r : r2;
    var d = norm(sub(b, a)), u = norm(cross(d, Math.abs(d[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0])), v = cross(d, u);
    for (var s = 0; s < seg; s++) {
      var t0 = s / seg * 2 * Math.PI, t1 = (s + 1) / seg * 2 * Math.PI;
      var n0 = add(scl(u, Math.cos(t0)), scl(v, Math.sin(t0))), n1 = add(scl(u, Math.cos(t1)), scl(v, Math.sin(t1)));
      var p0 = add(a, scl(n0, r)), p1 = add(a, scl(n1, r)), q0 = add(b, scl(n0, r2)), q1 = add(b, scl(n1, r2));
      [[p0, n0], [p1, n1], [q1, n1], [p0, n0], [q1, n1], [q0, n0]].forEach(function (x) { T.p.push(x[0][0], x[0][1], x[0][2]); T.n.push(x[1][0], x[1][1], x[1][2]); T.c.push(col[0], col[1], col[2]); T.e.push(e || 0); });
      if (caps !== false) { tri(T, b, q0, q1, col, e, d); tri(T, a, p1, p0, col, e, scl(d, -1)); }
    }
  }
  // A box of width w and height h along the segment a→b (conveyors, pipes, walkways).
  function beam(T, a, b, w, h, col, e) {
    var d = norm(sub(b, a)), u = norm(cross(d, Math.abs(d[2]) < 0.95 ? [0, 0, 1] : [1, 0, 0])), v = cross(u, d);
    var hu = scl(u, w / 2), hv = scl(v, h / 2), C = function (p, su, sv) { return add(add(p, scl(hu, su)), scl(hv, sv)); };
    var A = [C(a, -1, -1), C(a, 1, -1), C(a, 1, 1), C(a, -1, 1)], B = [C(b, -1, -1), C(b, 1, -1), C(b, 1, 1), C(b, -1, 1)];
    for (var k = 0; k < 4; k++) quad(T, A[k], A[(k + 1) % 4], B[(k + 1) % 4], B[k], col, e);
    quad(T, A[3], A[2], A[1], A[0], col, e); quad(T, B[0], B[1], B[2], B[3], col, e);
  }
  // A point a fraction f along a polyline.
  function along(pts, f) {
    var L = [0];
    for (var i = 1; i < pts.length; i++) L.push(L[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1], pts[i][2] - pts[i - 1][2]));
    var s = (f - Math.floor(f)) * L[L.length - 1];
    for (i = 1; i < pts.length; i++) if (s <= L[i]) { var t = (s - L[i - 1]) / Math.max(L[i] - L[i - 1], 1e-9); return add(pts[i - 1], scl(sub(pts[i], pts[i - 1]), t)); }
    return pts[pts.length - 1];
  }
  // A height field over a grid. h(i,j) gives z; colour(i,j,z,slope,ao) gives a colour.
  function heightField(T, nx, ny, x0, y0, dx, dy, h, colour, e) {
    var Z = new Float64Array(nx * ny);
    for (var j = 0; j < ny; j++) for (var i = 0; i < nx; i++) Z[j * nx + i] = h(i, j);
    var at = function (i, j) { i = clamp(i, 0, nx - 1); j = clamp(j, 0, ny - 1); return Z[j * nx + i]; };
    var N = [], C = [];
    for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) {
      var gx = (at(i + 1, j) - at(i - 1, j)) / (2 * dx), gy = (at(i, j + 1) - at(i, j - 1)) / (2 * dy);
      var n = norm([-gx, -gy, 1]);
      // Cheap ambient occlusion: how far the ground sits below its neighbours.
      var z = at(i, j), around = (at(i - 2, j) + at(i + 2, j) + at(i, j - 2) + at(i, j + 2)) / 4, ao = clamp(1 - (around - z) / (dx * 1.2), 0.45, 1.05);
      N.push(n); C.push(scl(colour(i, j, z, 1 - n[2], ao), ao));
    }
    for (j = 0; j < ny - 1; j++) for (i = 0; i < nx - 1; i++) {
      var k = [j * nx + i, j * nx + i + 1, (j + 1) * nx + i + 1, (j + 1) * nx + i];
      [0, 1, 2, 0, 2, 3].forEach(function (q) {
        var kk = k[q], ii = kk % nx, jj = Math.floor(kk / nx);
        T.p.push(x0 + ii * dx, y0 + jj * dy, Z[kk]); T.n.push(N[kk][0], N[kk][1], N[kk][2]); T.c.push(C[kk][0], C[kk][1], C[kk][2]); T.e.push(e ? e(ii, jj) : 0);
      });
    }
    return Z;
  }
  // Rainforest canopy, with variation; steep ground shows soil.
  function forest(x, y) { return forestTone(x, y); }
  // Rainforest in patches of different trees; regrowth paler.
  function forestTone(x, y) {
    var n = fbm(x / 420 + 4, y / 420), P = PAL.canopy, c = n < 0.5 ? mixv(P[0], P[1], n * 2) : mixv(P[1], P[2], (n - 0.5) * 2);
    var r = fbm(x / 160 - 3, y / 160 + 8);
    if (r > 0.64) c = mixv(c, [0.3, 0.36, 0.18], clamp((r - 0.64) / 0.14, 0, 1) * 0.55);
    return c;
  }
  function mixv(a, b, t) { return [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]; }

  // Unit-sphere triangles: an icosahedron, subdivided lev times.
  function icosphere(lev) {
    var t = (1 + Math.sqrt(5)) / 2, V = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]].map(norm);
    var F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    var tris = F.map(function (f) { return [V[f[0]], V[f[1]], V[f[2]]]; });
    for (var l = 0; l < lev; l++) {
      var out = [];
      tris.forEach(function (q) { var a = norm(add(q[0], q[1])), b = norm(add(q[1], q[2])), c = norm(add(q[2], q[0])); out.push([q[0], a, c], [a, q[1], b], [c, b, q[2]], [a, b, c]); });
      tris = out;
    }
    return tris;
  }

  // ---------- landscape ----------
  // The country around a site: forested ridges and valleys, a muddy river
  // in the valley below and a mountain range on the far side, in the haze.
  // Illustrative: real survey data replaces it inside the site. The site is
  // a rectangle (cx ± hx, cy ± hy) whose ground the scene gives with
  // siteZ(x, y); the hills rise from its edge. siteCol(x, y, z, slope) may
  // colour any ground (return null for natural cover); hole: the scene draws
  // the inside itself, so the land there sinks out of sight.
  function smoothstep(a, b, x) { var t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }
  function ridged(x, y, oct) {
    var a = 0, f = 1, w = 0.5, prev = 1;
    for (var i = 0; i < oct; i++) { var n = 1 - Math.abs(2 * vnoise(x * f + i * 17.3, y * f - i * 9.1) - 1); n *= n; a += w * n * prev; prev = n; f *= 2.03; w *= 0.5; }
    return a;
  }
  var MUD = hex('#5a4a36'), RIVER = hex('#4a3a26');
  function Landscape(st, o) {
    o = this.o = Object.assign({ feather: 650, margin: 1500, far: 14000, relief: 1, river: true, sink: 0.8 }, o);
    this.st = st;
    var span = 2 * Math.max(o.hx, o.hy) + 2 * o.margin;
    this.sn = o.step || clamp(Math.round(span / 260), 4, 48);
    this.sf = this.sn * 8;
    var sf = this.sf, snap = function (v, up) { return (up ? Math.ceil(v / sf) : Math.floor(v / sf)) * sf; };
    this.X0 = snap(o.cx - o.hx - o.margin); this.X1 = snap(o.cx + o.hx + o.margin, 1);
    this.Y0 = snap(o.cy - o.hy - o.margin); this.Y1 = snap(o.cy + o.hy + o.margin, 1);
    this.zw = o.z0 - 11; this.zr = o.z0 - 18;
    this.far(); this.water(); this.near();
    st.mist = [this.zw + 9, 22, 0.55, Math.max(o.hx, o.hy) + 150];
  }
  Landscape.prototype.hills = function (x, y) {
    var o = this.o, b = 240 * ridged(x / 1500 + 3.1, y / 1500 - 1.7, 5) + 40 * fbm(x / 300, y / 300);
    var along = (x - o.cx) * 0.45 + (y - o.cy) * 0.89;
    var range = smoothstep(2600, 9500, along) * 1250 * (0.3 + 0.7 * ridged(x / 3400 + 5.2, y / 3400 + 1.3, 4));
    return (b + range) * o.relief;
  };
  Landscape.prototype.riverY = function (x) { var o = this.o, u = x - o.cx; return o.cy - o.hy - 470 + 170 * Math.sin(u / 640) + 70 * Math.sin(u / 230 + 1); };
  Landscape.prototype.inSite = function (x, y) { var o = this.o; return Math.abs(x - o.cx) <= o.hx && Math.abs(y - o.cy) <= o.hy; };
  Landscape.prototype.height = function (x, y, hl) {
    var o = this.o, dx = Math.max(o.cx - o.hx - x, x - o.cx - o.hx, 0), dy = Math.max(o.cy - o.hy - y, y - o.cy - o.hy, 0), d = Math.hypot(dx, dy);
    if (d === 0) return o.siteZ(x, y) - (o.hole ? o.sink : 0);
    var zs = o.siteZ(clamp(x, o.cx - o.hx, o.cx + o.hx), clamp(y, o.cy - o.hy, o.cy + o.hy));
    var z = zs + (Math.max(o.z0, zs) + (hl === undefined ? this.hills(x, y) : hl) - zs) * smoothstep(0, o.feather, d);
    if (o.river) { var k = smoothstep(14, 330, Math.abs(y - this.riverY(x))); z = this.zr + (z - this.zr) * Math.pow(k, 0.7); }
    return z;
  };
  Landscape.prototype.colour = function (x, y, z, slope) {
    var o = this.o, c = o.siteCol ? o.siteCol(x, y, z, slope) : null;
    if (c) return c;
    if (o.river && z < this.zw + 1.2) return scl(MUD, 0.9 + 0.2 * vnoise(x / 30, y / 30));
    // Under real trees the ground is shaded understorey, not lit canopy.
    if (o.trees) { var dr = Math.hypot(x - o.cx, y - o.cy) / o.trees.R; if (dr < 1) return scl(forestTone(x, y), 0.42 + 0.58 * smoothstep(0.7, 1, dr)); }
    return forestTone(x, y);
  };
  // A grid mesh, indexed: heights, smooth normals, ambient occlusion, skirt.
  Landscape.prototype.grid = function (x0, y0, nx, ny, s, zf, skip, skirt) {
    var nv = nx * ny, Z = new Float32Array(nv), self = this, i, j, k;
    for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) Z[j * nx + i] = zf(x0 + i * s, y0 + j * s, j * nx + i);
    var at = function (i, j) { return Z[clamp(j, 0, ny - 1) * nx + clamp(i, 0, nx - 1)]; };
    var extra = skirt ? 2 * (nx + ny) : 0, P = new Float32Array((nv + extra * 2) * 3), N = new Float32Array(P.length), C = new Float32Array(P.length), E = new Float32Array(nv + extra * 2);
    for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) {
      k = j * nx + i;
      var x = x0 + i * s, y = y0 + j * s, z = Z[k];
      var n = norm([-(at(i + 1, j) - at(i - 1, j)) / (2 * s), -(at(i, j + 1) - at(i, j - 1)) / (2 * s), 1]);
      var a1 = (at(i - 2, j) + at(i + 2, j) + at(i, j - 2) + at(i, j + 2)) / 4, a2 = (at(i - 9, j) + at(i + 9, j) + at(i, j - 9) + at(i, j + 9)) / 4;
      var ao = clamp(1 - (a1 - z) / (s * 1.6) - (a2 - z) / (s * 22), 0.55, 1.1);
      var c = scl(this.colour(x, y, z, 1 - n[2]), ao);
      P[k * 3] = x; P[k * 3 + 1] = y; P[k * 3 + 2] = z; N[k * 3] = n[0]; N[k * 3 + 1] = n[1]; N[k * 3 + 2] = n[2]; C[k * 3] = c[0]; C[k * 3 + 1] = c[1]; C[k * 3 + 2] = c[2];
    }
    var I = [];
    for (j = 0; j < ny - 1; j++) for (i = 0; i < nx - 1; i++) {
      if (skip && skip(x0 + i * s, y0 + j * s, x0 + (i + 1) * s, y0 + (j + 1) * s)) continue;
      var a = j * nx + i;
      I.push(a, a + 1, a + nx + 1, a, a + nx + 1, a + nx);
    }
    if (skirt) {
      // Round the border: a curtain hanging below the edge hides cracks.
      var ring = [];
      for (i = 0; i < nx; i++) ring.push(i);
      for (j = 1; j < ny; j++) ring.push(j * nx + nx - 1);
      for (i = nx - 2; i >= 0; i--) ring.push((ny - 1) * nx + i);
      for (j = ny - 2; j > 0; j--) ring.push(j * nx);
      ring.push(0);
      var b0 = nv;
      ring.forEach(function (q, r) {
        var t = b0 + r * 2;
        for (var u = 0; u < 3; u++) { P[t * 3 + u] = P[q * 3 + u]; N[t * 3 + u] = N[q * 3 + u]; C[t * 3 + u] = C[q * 3 + u]; P[(t + 1) * 3 + u] = P[q * 3 + u]; N[(t + 1) * 3 + u] = N[q * 3 + u]; C[(t + 1) * 3 + u] = C[q * 3 + u] * 0.6; }
        P[(t + 1) * 3 + 2] -= skirt;
        if (r) I.push(t - 2, t, t + 1, t - 2, t + 1, t - 1);
      });
    }
    return { p: P, n: N, c: C, e: E, i: new Uint32Array(I) };
  };
  Landscape.prototype.far = function () {
    var o = this.o, sf = this.sf, R = Math.ceil(o.far / sf) * sf, self = this;
    var gx0 = Math.floor((o.cx - R) / sf) * sf, gy0 = Math.floor((o.cy - R) / sf) * sf, n = Math.round(2 * R / sf) + 1;
    var T = this.grid(gx0, gy0, n, n, sf, function (x, y) { return self.height(x, y); }, function (x0, y0, x1, y1) {
      return x0 >= self.X0 - 1e-6 && x1 <= self.X1 + 1e-6 && y0 >= self.Y0 - 1e-6 && y1 <= self.Y1 + 1e-6;
    });
    this.st.mesh('land_far', T, null, { rough: 0.92, tex: 3 });
  };
  Landscape.prototype.water = function () {
    if (!this.o.river) return;
    var o = this.o, T = T0(), R = o.far, st = 40, w = 110, z = this.zw;
    for (var x = o.cx - R; x < o.cx + R; x += st) {
      var a = this.riverY(x), b = this.riverY(x + st);
      quad(T, [x, a - w, z], [x + st, b - w, z], [x + st, b + w, z], [x, a + w, z], RIVER);
    }
    this.st.mesh('river', T, null, { rough: 0.55, shadow: false });
  };
  // Real trees in the forest near the site, shrinking into the canopy
  // texture toward the edge of the radius. Only where the ground is forest.
  Landscape.prototype.plant = function (opts) {
    opts = Object.assign({ R: 600, s: 9 }, this.o.trees || {}, opts || {});
    var o = this.o, list = [], R = opts.R, s = opts.s;
    for (var y = o.cy - R; y < o.cy + R; y += s) for (var x = o.cx - R; x < o.cx + R; x += s) {
      var jx = x + (hash(x * 0.13, y * 0.71) - 0.5) * s * 0.95, jy = y + (hash(y * 0.29 + 3.1, x * 0.17 - 7.7) - 0.5) * s * 0.95;
      var dr = Math.hypot(jx - o.cx, jy - o.cy) / R; if (dr > 1) continue;
      var z = this.height(jx, jy); if (o.river && z < this.zw + 2.5) continue;
      var r0 = hash(jx * 0.37, jy * 0.61), em = r0 > 0.95, taper = 1 - smoothstep(0.65, 1, dr) * 0.8;
      var h = (em ? 44 + 14 * hash(jx, 3) : 20 + 16 * fbm(jx / 90, jy / 90) + 7 * r0) * taper, cr = (em ? 10 + 4 * hash(jx, 1) : 0.55 * s + 0.4 * s * hash(1, jy)) * (0.6 + 0.4 * taper);
      var col = forestTone(jx, jy), v = 0.75 + 0.5 * hash(jx + 1.3, jy + 2.1), hu = hash(jx + 5.7, jy - 3.3);
      col = [col[0] * v * (hu > 0.93 ? 1.45 : 1), col[1] * v * (hu > 0.97 ? 0.85 : 1.02), col[2] * v * 0.95];
      list.push({ x: jx, y: jy, z: z - 1.2, yaw: r0 * 6.2832, r: cr, h: h, c: col });
    }
    this.treeList = list; this.replant();
  };
  // Keep only trees standing on forest (call again when a clearing grows).
  Landscape.prototype.replant = function () {
    var o = this.o, open = function (x, y, z) { return !!(o.siteCol && o.siteCol(x, y, z, 0)) || !!(o.clear && o.clear(x, y)); }, out = [];
    // Below the canopy: a mid storey here and there, and a wall of
    // saplings and brush where the forest meets a clearing.
    var self = this;
    (this.treeList || []).forEach(function (t) {
      // Inside the site the ground is the site's own surface, not the sunk hole.
      if (self.inSite(t.x, t.y)) t = Object.assign({}, t, { z: o.siteZ(t.x, t.y) - 1.2 });
      if (open(t.x, t.y, t.z + 1.2)) return;
      out.push(t);
      var d = 24, edge = open(t.x + d, t.y, t.z) || open(t.x - d, t.y, t.z) || open(t.x, t.y + d, t.z) || open(t.x, t.y - d, t.z), k = hash(t.x * 0.7 + 1.1, t.y * 0.3 - 2.2);
      if (edge || k < 0.3) out.push({ x: t.x + 2.5, y: t.y - 2, z: t.z, yaw: t.yaw + 2, r: t.r * 0.85, h: t.h * 0.5, c: scl(t.c, 0.85) });
      if (edge) out.push({ x: t.x - 2, y: t.y + 2.5, z: t.z, yaw: t.yaw + 4, r: 3.2 + 1.5 * k, h: 4.5 + 2 * k, c: scl(t.c, 0.95) });
    });
    this.st.trees('forest', out);
  };

  // The fine ground around (and in) the site; call again when the site changes.
  Landscape.prototype.near = function () {
    var o = this.o, s = this.sn, self = this, nx = Math.round((this.X1 - this.X0) / s) + 1, ny = Math.round((this.Y1 - this.Y0) / s) + 1;
    if (!this.hl) { this.hl = new Float32Array(nx * ny); for (var j = 0; j < ny; j++) for (var i = 0; i < nx; i++) this.hl[j * nx + i] = this.hills(this.X0 + i * s, this.Y0 + j * s); }
    var hl = this.hl, inner = o.hole ? function (x0, y0, x1, y1) { return self.inSite(x0 + 0.01, y0 + 0.01) && self.inSite(x1 - 0.01, y1 - 0.01) && self.inSite(x0 + s * 1.01, y0 + s * 1.01) && self.inSite(x1 - s * 1.01, y1 - s * 1.01); } : null;
    var T = this.grid(this.X0, this.Y0, nx, ny, s, function (x, y, k) { return self.height(x, y, hl[k]); }, inner, 60);
    this.st.mesh('land', T, null, { rough: 0.92, tex: 3 });
  };

  // ---------- the controls around a stage ----------
  function css(c, a) { return 'rgba(' + Math.round(c[0] * 255) + ',' + Math.round(c[1] * 255) + ',' + Math.round(c[2] * 255) + ',' + (a === undefined ? 1 : a) + ')'; }
  function UI(root) {
    var self = this;
    this.root = root;
    ['sub', 'story', 'kpis', 'key', 'tip', 'play', 'tl', 'clock', 'spark'].forEach(function (k) { self[k] = root.querySelector('.' + k); });
    this.t = root.querySelector('[name=t]');
    root.querySelector('.adj').addEventListener('click', function () { root.classList.toggle('drawn'); });
    root.querySelector('.drawer .x').addEventListener('click', function () { root.classList.remove('drawn'); });
    root.addEventListener('input', function (e) { var o = e.target.nextElementSibling; if (o && o.tagName === 'OUTPUT') o.value = e.target.value; });
    root.querySelector('.view').addEventListener('pointerleave', function () { self.hideTip(); });
  }
  UI.prototype.val = function (n) {
    var el = this.root.querySelector('[name=' + n + ']');
    if (!el) return null;
    if (el.type === 'checkbox') return el.checked;
    if (el.type === 'radio') { var c = this.root.querySelector('[name=' + n + ']:checked'); return c ? c.value : null; }
    return parseFloat(el.value);
  };
  UI.prototype.set = function (n, v) { var el = this.root.querySelector('[name=' + n + ']'); if (!el) return; el.value = v; var o = el.nextElementSibling; if (o && o.tagName === 'OUTPUT') o.value = v; };
  UI.prototype.ready = function () { this.root.classList.add('ready'); };
  UI.prototype.playing = function (on) { this.play.classList.toggle('on', !!on); };
  UI.prototype.kpi = function (list) {
    this.kpis.innerHTML = list.map(function (k) { return '<div class="kpi' + (k[2] ? ' k-' + k[2] : '') + '"><b>' + k[0] + '</b><span>' + k[1] + '</span></div>'; }).join('');
  };
  UI.prototype.say = function (sub, story) { if (sub !== null && sub !== undefined) this.sub.textContent = sub; if (story !== undefined) this.story.textContent = story; };
  UI.prototype.legendRamp = function (title, f, lo, hi) {
    var st = []; for (var i = 0; i <= 10; i++) st.push(css(f(i / 10)) + ' ' + i * 10 + '%');
    this.key.innerHTML = title + '<div class="rampbar" style="background:linear-gradient(90deg,' + st.join(',') + ')"></div><div class="ends"><span>' + lo + '</span><span>' + hi + '</span></div>';
  };
  UI.prototype.legendSw = function (title, items) {
    this.key.innerHTML = (title ? title + '<br>' : '') + items.map(function (x) { return '<span class="sw" style="background:' + css(x[0]) + '"></span>' + x[1]; }).join('');
  };
  UI.prototype.showTip = function (html, x, y) {
    var t = this.tip, v = this.root.querySelector('.view'), W = v.clientWidth, H = v.clientHeight;
    t.innerHTML = html; t.classList.add('on');
    var w = t.offsetWidth, h = t.offsetHeight, px = x + 16, py = y + 14;
    if (px + w > W - 10) px = x - w - 16; if (py + h > H - 80) py = y - h - 14;
    t.style.transform = 'translate(' + Math.max(8, px) + 'px,' + Math.max(8, py) + 'px)';
  };
  UI.prototype.hideTip = function () { this.tip.classList.remove('on'); };
  // Hover over named places: the nearest anchor on screen within reach.
  UI.prototype.anchors = function (st, list) {
    var self = this;
    st.onhover = function (ray, x, y) {
      var best = null, bd = 70;
      list.forEach(function (a) { var p = st.project(a.at); if (!p) return; var d = Math.hypot(p[0] - x, p[1] - y); if (d < bd) { bd = d; best = a; } });
      if (best) self.showTip(best.html(), x, y); else self.hideTip();
    };
  };
  // Bars behind the scrubber: one per step, lit up to the current one.
  UI.prototype.sparkBars = function (vals, cls) {
    var n = vals.length, mx = Math.max.apply(null, vals.concat([1e-9])), W = 1000, H = 100, bw = W / Math.max(n, 1), h = '';
    for (var i = 0; i < n; i++) {
      var y = H - Math.max(vals[i] / mx * H, vals[i] > 0 ? 3 : 0);
      h += '<rect class="sb ' + ((cls && cls[i]) || '') + '" data-i="' + i + '" x="' + (i * bw + bw * 0.12) + '" y="' + y + '" width="' + Math.max(bw * 0.76, 1) + '" height="' + (H - y) + '"/>';
    }
    this.spark.innerHTML = '<svg viewBox="0 0 ' + W + ' ' + H + '" preserveAspectRatio="none">' + h + '</svg>';
  };
  UI.prototype.sparkMark = function (t) {
    this.spark.querySelectorAll('.sb').forEach(function (r) { r.classList.toggle('on', +r.dataset.i < t); });
  };
  // A play loop over the t slider: step(t) is called each tick; delay(t) gives the wait.
  UI.prototype.player = function (step, delay) {
    var self = this, timer = 0;
    var stop = function () { clearTimeout(timer); timer = 0; self.playing(false); };
    var tick = function () {
      if (+self.t.value >= +self.t.max) { stop(); return; }
      self.t.value = +self.t.value + 1; step(+self.t.value);
      timer = setTimeout(tick, delay(+self.t.value));
    };
    this.play.addEventListener('click', function () {
      if (timer) { stop(); return; }
      if (+self.t.value >= +self.t.max) { self.t.value = 0; step(0); }
      self.playing(true); timer = setTimeout(tick, 120);
    });
    this.t.addEventListener('pointerdown', stop);
    return { stop: stop, start: function () { if (!timer) self.play.click(); }, on: function () { return !!timer; } };
  };

  window.MineStage = {
    UI: UI, css: css,
    Stage: Stage, PAL: PAL, T0: T0, tri: tri, quad: quad, quad4: quad4, beam: beam, along: along, box: box, cylinder: cylinder, heightField: heightField, forest: forest,
    fbm: fbm, mix: mixv, Landscape: Landscape, smoothstep: smoothstep, ridged: ridged, m: { sub: sub, add: add, scl: scl, dot: dot, cross: cross, norm: norm, lerp: lerp, clamp: clamp }
  };
})();
