// An expression rig for one clay character. Coordinates measured in the 624px tiles.
// Brow samples run left -> right. Eyes [x,y], nose [x,y], mouth [left x/y,
// top centre, bottom centre, right x/y, cavity depth], then chin and cheek lift.
(() => {
  'use strict';
  const poses = [
    {
      brow: [147, 110, 117, 112, 107, 141],
      eyes: [259, 201, 371, 201],
      nose: [314, 256],
      mouth: [202, 321, 337, 471, 427, 320, 46],
      chin: 545,
      lift: 18,
    },
    {
      brow: [182, 192, 185, 180, 185, 175],
      eyes: [260, 225, 373, 228],
      nose: [322, 286],
      mouth: [256, 407, 365, 422, 383, 409, 0],
      chin: 512,
      lift: 24,
    },
    {
      brow: [176, 141, 189, 193, 202, 177],
      eyes: [258, 244, 385, 245],
      nose: [324, 313],
      mouth: [214, 431, 391, 434, 443, 431, 6],
      chin: 533,
      lift: 6,
    },
    {
      brow: [214, 197, 158, 160, 197, 210],
      eyes: [254, 274, 375, 275],
      nose: [315, 321],
      mouth: [227, 470, 403, 471, 404, 470, 36],
      chin: 530,
      lift: 0,
    },
    {
      brow: [150, 112, 120, 115, 113, 148],
      eyes: [252, 211, 372, 208],
      nose: [316, 277],
      mouth: [272, 383, 339, 421, 359, 379, 0],
      chin: 508,
      lift: 13,
    },
    {
      brow: [177, 150, 185, 187, 154, 176],
      eyes: [255, 216, 373, 218],
      nose: [315, 278],
      mouth: [199, 429, 343, 407, 437, 399, 26],
      chin: 523,
      lift: 18,
    },
    {
      brow: [181, 142, 171, 196, 209, 187],
      eyes: [263, 246, 380, 250],
      nose: [320, 313],
      mouth: [229, 421, 410, 421, 419, 354, 0],
      chin: 520,
      lift: 8,
    },
    {
      brow: [172, 130, 146, 145, 128, 165],
      eyes: [259, 226, 375, 223],
      nose: [316, 285],
      mouth: [235, 455, 367, 498, 391, 457, 48],
      chin: 551,
      lift: 0,
    },
  ];
  const N = 120,
    side = 624,
    center = side / 2;
  const clamp = (x) => Math.min(1, Math.max(0, x));
  const mix = (a, b, t) => a + (b - a) * t;
  function smooth(x) {
    x = clamp(x);
    return x * x * (3 - 2 * x);
  }
  function sample(keys, values, v) {
    for (let k = 1; k < keys.length; k++)
      if (v <= keys[k]) return mix(values[k - 1], values[k], (v - keys[k - 1]) / (keys[k] - keys[k - 1]));
    return values[values.length - 1];
  }

  // Every expression shares the same triangle topology. Separate volumes for the
  // skull, chin, cheeks, eyelids, brow ridges, nose, moustache, lips and oral cavity.
  function sculpt(p) {
    const data = new Float32Array((N + 1) * (N + 1) * 3);
    const [ex, ey, fx, fy] = p.eyes,
      [nx, ny] = p.nose;
    const [lx, ly, top, bot, rx, ry, cavity] = p.mouth;
    const browX = [186, 238, 285, 340, 390, 438];
    const rows = [0, 80, 158, 225, 282, 312, 358, 403, 449, 525, 598, 624];
    let offset = 0;
    for (let j = 0; j <= N; j++)
      for (let i = 0; i <= N; i++) {
        const u = (i * side) / N,
          v = (j * side) / N;
        const weight = 1 - smooth((Math.abs(u - center) - 110) / 112);
        const brow = sample(browX, p.brow, u);
        const eye = mix(ey, fy, smooth((u - 277) / 70));
        const corner = mix(ly, ry, smooth((u - 260) / 104));
        const corners = smooth(Math.abs(u - center) / 102);
        const mouthTop = mix(top, corner - 5, corners);
        const mouthBase = mix(bot, corner + 5, corners);
        const bridge = Math.min(ny, mouthTop - 20);
        const ys = [
          0,
          80,
          brow,
          eye,
          bridge,
          mix(bridge, mouthTop, 0.43),
          mouthTop,
          (mouthTop + mouthBase) * 0.5,
          mouthBase,
          p.chin,
          598,
          624,
        ];
        const y = mix(v, sample(rows, ys, v), weight);
        const fx0 = sample([0, 154, 254, 312, 372, 470, 624], [0, 154, ex, nx, fx, 470, 624], u);
        const mx = sample([0, 120, 210, 312, 414, 504, 624], [0, 120, lx, (lx + rx) / 2, rx, 504, 624], u);
        const lower = smooth((v - 288) / 82) * (1 - smooth((v - 420) / 102));
        const x = mix(u, mix(fx0, mx, lower), smooth((v - 80) / 75) * (1 - smooth((v - 476) / 104)));
        const bump = (a, b, w, h) => Math.exp(-((x - a) ** 2 / (w * w) + (y - b) ** 2 / (h * h)));
        const dx = x - center;
        const skull = Math.max(0, 1 - (dx / 225) ** 2 - ((y - 274) / 268) ** 2);
        let z = 128 * Math.pow(skull, 0.68);
        z += 33 * bump(center, p.chin - 54, 130, 72);
        z += (23 + p.lift) * (bump(183, ny + 42, 68, 76) + bump(441, ny + 42, 68, 76));
        z += 20 * (bump(ex, ey, 48, 42) + bump(fx, fy, 48, 42));
        z += 13 * bump(center, brow, 126, 21);
        z += 58 * bump(nx, ny, 51, 43) + 17 * bump(nx, ny - 46, 26, 52);
        z += 21 * bump(nx, ny + 54, 109, 33);
        z += 12 * bump((lx + rx) / 2, mouthBase, 80, 14);
        z -= cavity * bump((lx + rx) / 2, (top + bot) / 2, (rx - lx) * 0.37, Math.max(9, (bot - top) * 0.36));
        data[offset++] = x;
        data[offset++] = y;
        data[offset++] = z;
      }
    return data;
  }

  const vertex = /* glsl */ `#version 300 es
    precision highp float;
    layout(location=0) in vec3 a;
    layout(location=1) in vec3 b;
    uniform vec2 tileA, tileB;
    uniform float t, direction;
    out vec2 uvA, uvB;
    out vec3 position;
    out float influence;
    void main() {
      uvA=(tileA+clamp(a.xy,vec2(.5),vec2(623.5))/624.)*.5;
      uvB=(tileB+clamp(b.xy,vec2(.5),vec2(623.5))/624.)*.5;
      // The lower jaw settles just after the eyes. Smooth start and end at rest.
      float jaw=smoothstep(290.,465.,(a.y+b.y)*.5);
      float pose=smoothstep(.04+jaw*.075,.91+jaw*.075,t);
      vec3 p=mix(a,b,pose);
      influence=smoothstep(0.,54.,p.z);
      float wave=sin(t*3.14159265);
      float yaw=.092*wave*direction;
      float pitch=.033*sin(t*6.2831853)*wave;
      vec3 q=p-vec3(312.,285.,72.);
      q.xz=mat2(cos(yaw),-sin(yaw),sin(yaw),cos(yaw))*q.xz;
      q.yz=mat2(cos(pitch),-sin(pitch),sin(pitch),cos(pitch))*q.yz;
      // Small perspective change as the character leans toward the camera.
      q.xy*=1.+wave*q.z/4900.;
      q+=vec3(312.,285.+wave*3.3,72.);
      position=mix(p,q,influence);
      gl_Position=vec4(position.x/312.-1.,1.-position.y/312.,-position.z/330.,1.);
    }`;
  const fragment = /* glsl */ `#version 300 es
    precision highp float;
    uniform sampler2D skinA, skinB;
    uniform float t;
    in vec2 uvA,uvB;
    in vec3 position;
    in float influence;
    out vec4 color;
    void main() {
      // Shorter hand-over on high-contrast features prevents double teeth and pupils.
      float jaw=smoothstep(290.,420.,position.y);
      float s=mix(smoothstep(0.,1.,t),smoothstep(.26+.08*jaw,.66+.08*jaw,t),influence);
      vec3 albedo=mix(texture(skinA,uvA).rgb,texture(skinB,uvB).rgb,s);
      vec3 normal=normalize(cross(dFdy(position),dFdx(position)));
      float key=dot(normal,normalize(vec3(-.5,-.6,1.)));
      float light=1.+.085*(key-.65)*influence*sin(3.14159265*t);
      color=vec4(albedo*light,1.);
    }`;

  function renderer(canvas) {
    const gl = canvas.getContext('webgl2', { alpha: false, antialias: true, depth: true });
    if (!gl) return null;
    const program = gl.createProgram();
    const geometry = new Map(),
      skins = new Map();
    const index = gl.createBuffer();
    function dispose() {
      geometry.forEach((buf) => gl.deleteBuffer(buf));
      skins.forEach((tex) => gl.deleteTexture(tex));
      gl.deleteBuffer(index);
      gl.deleteProgram(program);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    }
    try {
      for (const [type, src] of [
        [gl.VERTEX_SHADER, vertex],
        [gl.FRAGMENT_SHADER, fragment],
      ]) {
        const shader = gl.createShader(type);
        gl.shaderSource(shader, src);
        gl.compileShader(shader);
        gl.attachShader(program, shader);
        gl.deleteShader(shader);
      }
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
      gl.useProgram(program);
      gl.enable(gl.DEPTH_TEST);
      const faces = new Uint16Array(N * N * 6);
      let k = 0;
      for (let j = 0; j < N; j++)
        for (let i = 0; i < N; i++) {
          const a = j * (N + 1) + i,
            b = a + N + 1;
          faces.set([a, b, a + 1, a + 1, b, b + 1], k);
          k += 6;
        }
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, index);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, faces, gl.STATIC_DRAW);
      const uniform = (name) => gl.getUniformLocation(program, name);
      const time = uniform('t');
      gl.uniform1i(uniform('skinA'), 0);
      gl.uniform1i(uniform('skinB'), 1);
      const tiles = [uniform('tileA'), uniform('tileB')];
      function bind(i, slot, image) {
        if (!geometry.has(i)) {
          const buf = gl.createBuffer();
          gl.bindBuffer(gl.ARRAY_BUFFER, buf);
          gl.bufferData(gl.ARRAY_BUFFER, sculpt(poses[i]), gl.STATIC_DRAW);
          geometry.set(i, buf);
        }
        gl.bindBuffer(gl.ARRAY_BUFFER, geometry.get(i));
        gl.vertexAttribPointer(slot, 3, gl.FLOAT, false, 0, 0);
        gl.enableVertexAttribArray(slot);
        gl.activeTexture(gl.TEXTURE0 + slot);
        if (!skins.has(image)) {
          const tex = gl.createTexture();
          gl.bindTexture(gl.TEXTURE_2D, tex);
          gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
          gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
          gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
          skins.set(image, tex);
        }
        gl.bindTexture(gl.TEXTURE_2D, skins.get(image));
        gl.uniform2f(tiles[slot], i & 1, (i >> 1) & 1);
      }
      return {
        prepare(from, to, images) {
          bind(from, 0, images[from >> 2]);
          bind(to, 1, images[to >> 2]);
          gl.uniform1f(uniform('direction'), to > from ? 1 : -1);
        },
        render(t) {
          gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
          gl.uniform1f(time, t);
          gl.drawElements(gl.TRIANGLES, faces.length, gl.UNSIGNED_SHORT, 0);
        },
        dispose,
      };
    } catch (e) {
      dispose();
      console.warn('MoodFace', e);
      return null;
    }
  }

  let state = null;
  function stop() {
    if (!state) return;
    const s = state;
    state = null;
    cancelAnimationFrame(s.frame);
    s.gl?.dispose();
    s.poster.remove();
    s.canvas.remove();
    s.overlay.remove();
  }
  function mount(el) {
    const images = [1, 2].map((n) => {
      const img = new Image();
      img.src = '/art/moods' + n + '.webp';
      return img;
    });
    const poster = document.createElement('div'),
      overlay = document.createElement('div');
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = side;
    for (const node of [poster, overlay, canvas])
      node.style.cssText =
        'position:absolute;inset:0;width:100%;height:100%;pointer-events:none;background-size:200% 200%;';
    canvas.style.display = overlay.style.display = 'none';
    el.replaceChildren(poster, overlay, canvas);
    const s = { el, images, poster, overlay, canvas, gl: undefined, current: -1, next: -1, frame: 0 };
    canvas.addEventListener('webglcontextlost', () => {
      if (state !== s) return;
      cancelAnimationFrame(s.frame);
      s.gl = null;
      s.frame = 0;
      show(el, s.next, false);
    });
    return s;
  }
  function paint(node, i) {
    node.style.backgroundImage = 'url(/art/moods' + (1 + (i >> 2)) + '.webp)';
    node.style.backgroundPosition = (i & 1) * 100 + '% ' + ((i >> 1) & 1) * 100 + '%';
  }
  function show(el, i, animate = false) {
    if (!Number.isInteger(i) || i < 0 || i > 7 || !el) return;
    if (state?.el !== el || state.poster.parentNode !== el) {
      stop();
      state = mount(el);
    }
    const s = state;
    s.next = i;
    const instant = s.current < 0 || !animate || matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (!instant && s.frame) return; // Finish the current movement, then go to the latest cue.
    if (!instant && i === s.current) return;
    cancelAnimationFrame(s.frame);
    s.frame = 0;
    const from = s.current;
    s.current = i;
    s.canvas.style.display = s.overlay.style.display = 'none';
    if (instant) {
      paint(s.poster, i);
      return;
    }
    const loaded = s.images.every((img) => img.complete && img.naturalWidth);
    if (loaded && s.gl === undefined) s.gl = renderer(s.canvas);
    let gpu = loaded && !!s.gl;
    if (gpu) {
      try {
        s.gl.prepare(from, i, s.images);
      } catch (err) {
        console.warn('MoodFace', err);
        gpu = false;
      }
    }
    if (!gpu) {
      paint(s.overlay, i);
      s.overlay.style.opacity = '0';
      s.overlay.style.display = 'block';
    }
    let start;
    function frame(now) {
      if (state !== s) return;
      if (!el.isConnected) {
        stop();
        return;
      }
      start ??= now;
      const t = Math.min(1, (now - start) / 850);
      if (t === 1) {
        paint(s.poster, i);
        s.canvas.style.display = s.overlay.style.display = 'none';
        s.frame = 0;
        if (s.next !== i) show(el, s.next, true);
        return;
      }
      if (gpu) {
        s.gl.render(t);
        s.canvas.style.display = 'block';
      } else s.overlay.style.opacity = String(smooth(t));
      s.frame = requestAnimationFrame(frame);
    }
    s.frame = requestAnimationFrame(frame);
  }
  globalThis.MoodFace = { show, stop };
})();
