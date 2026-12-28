// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

import { boardPress, boardSurface } from './press.js'

// Geometry, shaders and material format from RS-Key/landing (public/motion.js).
// Keep textures and models with each book version so older builds work offline.
// The relief texture stores the outermost surface on each side in millimetres.
const boardSpace = `
  uniform bool capture;
  uniform vec4 boot;
  uniform vec2 printScale;
  uniform mat4 orientation;
  const float depthRange = 8.;`
const vertex = `#version 300 es
  layout(location=0) in vec3 position;
  layout(location=1) in vec4 paint;
  uniform vec3 lens;
  uniform vec2 framing;
  ${boardSpace}
  out vec3 local, eye;
  out vec4 base;

  void main() {
    local = position / 500.0;
    if (capture) {
      gl_Position = vec4(2. * local.xy * printScale, 0., 1.);
      return;
    }
    // Only the cap rises above the switch housing at 2.23 mm.
    if (boot.z > 0. && local.z > 2.23 && distance(local.xy, boot.xy) < 2.) {
      local.z = max(2.235, local.z - boot.z);
    }
    base = paint;
    vec3 p = mat3(orientation) * local;
    eye = p;
    float w = lens.x - p.z;
    vec2 xy = p.xy * lens.yz * (2. * framing.y);
    gl_Position = vec4(xy.x, xy.y + framing.x * w, -p.z * 3., w);
  }`
const fragment = `#version 300 es
  precision highp float;
  uniform sampler2D front, back, panel, relief;
  uniform bool display;
  uniform vec3 lens;
  ${boardSpace}
  in vec3 local, eye;
  in vec4 base;
  out vec4 color;

  float shadow(vec2 uv, vec3 ray, float distance, float level) {
    vec2 height = textureLod(relief, uv + ray.xy * printScale * distance, level).rg;
    float blocker = (local.z > 0. ? height.r : height.g) * depthRange;
    float gap = blocker - abs(local.z) - abs(ray.z) * distance;
    return smoothstep(.05, .32 + .3 * distance, gap);
  }

  void main() {
    if (capture) {
      color = vec4(local.z, -local.z, 0., 0.) / depthRange;
      return;
    }
    vec3 n = normalize(cross(dFdx(eye), dFdy(eye)));
    vec3 objectNormal = normalize(cross(dFdx(local), dFdy(local)));
    vec3 view = normalize(vec3(0., 0., lens.x) - eye);
    vec3 reflected = reflect(-view, n);
    float rim = 1. - clamp(dot(view, n), 0., 1.);
    if (base.a > .5) {
      color = vec4(texture(panel, base.xy).rgb + .04 * rim * rim, 1.);
      return;
    }

    // Face textures carry albedo and metallic. Vertical walls use vertex materials.
    vec2 uv = .5 + local.xy * printScale;
    bool rear = local.z < 0.;
    vec4 ink = rear ? texture(back, vec2(1. - uv.x, uv.y), -.35) : texture(front, uv, -.35);
    float plane = smoothstep(.78, .99, sign(local.z) * objectNormal.z);
    float face = display && !rear ? 0. : plane * smoothstep(.05, .49, ink.a);
    vec3 albedo = mix(base.rgb, ink.rgb, face);
    float metal = mix(base.a * 2., clamp(2. - 2. * ink.a, 0., 1.), face);

    // Intersect the reflection with a nearby studio surround in camera space.
    vec3 studio = normalize(reflected + 3. * eye / lens.x);
    vec3 key = normalize(vec3(-1., .62, .8));
    vec3 fill = normalize(vec3(.58, -.92, .48));
    float diffuse = .41 + .75 * max(dot(n, key), 0.) + .5 * max(dot(n, fill), 0.);
    float stripe = 1. - smoothstep(.03, .32, abs(studio.x + .26 * studio.y + .69));
    float softbox = 1. - smoothstep(.015, .35, abs(studio.x + .26 * studio.y + .22 * studio.z - .39));
    float shine = stripe + softbox * smoothstep(-.65, .25, studio.z);
    vec3 tint = mix(vec3(1.), albedo, .65 * metal);
    vec3 finish = albedo * sqrt(diffuse) * (1. - .2 * metal);
    finish += vec3(.005, .045, .06) * max(0., albedo.b - albedo.r);
    finish += tint * (shine * (.075 + .35 * metal * metal) + .14 * rim * rim);
    finish -= .75 * max(finish - .89, 0.);
    if (face > .0) {
      vec3 ray = transpose(mat3(orientation)) * mix(fill, key, smoothstep(-.35, .1, dot(n, key)));
      float shade = .45 * shadow(uv, ray, .32, 1.)
                  + .35 * shadow(uv, ray, .83, 2.)
                  + .2 * shadow(uv, ray, 1.65, 3.);
      finish *= 1. - .56 * shade * face;
    }
    if (display && !rear) {
      float glass = smoothstep(.14, .52, -reflected.y) * (1. - smoothstep(.02, .17, abs(view.x + .025)));
      finish += .15 * glass * plane;
    }
    if (boot.w > 0. && !rear) {
      float r = distance(local.xy, vec2(0., 1.98));
      vec3 glow = vec3(.08, .76, 1.);
      finish = mix(finish, vec3(.83, 1., 1.), boot.w * (1. - smoothstep(.28, .74, r)));
      finish += boot.w * glow * (.8 * exp(-.46 * r * r) + .36 * exp(-.09 * r * r));
    }
    color = vec4(finish, 1.);
  }`

function captureRelief(gl, uniform, map, unit, count) {
  // One top-down pass per mesh. MAX keeps the highest component on each face.
  const relief = gl.createTexture()
  const target = gl.createFramebuffer()
  const width = map.naturalWidth / 2, height = map.naturalHeight / 2
  gl.activeTexture(gl.TEXTURE0 + unit)
  gl.bindTexture(gl.TEXTURE_2D, relief)
  gl.texStorage2D(gl.TEXTURE_2D, 4, gl.RG8, width, height)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_NEAREST)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE)
  gl.bindFramebuffer(gl.FRAMEBUFFER, target)
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, relief, 0)
  if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) return false
  gl.viewport(0, 0, width, height)
  gl.uniform1i(uniform('capture'), 1)
  gl.enable(gl.BLEND)
  gl.blendEquation(gl.MAX)
  gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_SHORT, 0)
  gl.disable(gl.BLEND)
  gl.bindFramebuffer(gl.FRAMEBUFFER, null)
  gl.deleteFramebuffer(target)
  gl.generateMipmap(gl.TEXTURE_2D)
  gl.uniform1i(uniform('capture'), 0)
  gl.uniform1i(uniform('relief'), unit)
  return true
}

function renderer(canvas, data, maps, panels, boot) {
  const gl = canvas.getContext('webgl2', { powerPreference: 'low-power', antialias: true })
  if (!gl) return
  const program = gl.createProgram()
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type)
    gl.shaderSource(shader, source)
    gl.compileShader(shader)
    gl.attachShader(program, shader)
    gl.deleteShader(shader)
  }
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return
  gl.useProgram(program)
  gl.enable(gl.DEPTH_TEST)
  const uniform = name => gl.getUniformLocation(program, name)
  const framing = uniform('framing')
  const orientation = uniform('orientation')
  gl.uniform1i(uniform('back'), maps.length - 1)
  gl.uniform1i(uniform('display'), panels.length > 0 ? 1 : 0)
  // Front camera (rotation, distance, focal scales), UV scales, then indexed geometry.
  const lens = new Float32Array(data, 36, 3)
  gl.uniform3fv(uniform('lens'), lens)
  gl.uniform2fv(uniform('printScale'), new Float32Array(data, 48, 2))
  const bytes = new DataView(data).getUint32(56, true) * 10
  const vertices = new Int16Array(data, 60, bytes / 2)
  const indices = new Uint16Array(data, 60 + bytes)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW)
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW)
  gl.vertexAttribPointer(0, 3, gl.SHORT, false, 10, 0)
  gl.vertexAttribPointer(1, 4, gl.UNSIGNED_BYTE, true, 10, 6)
  gl.enableVertexAttribArray(0)
  gl.enableVertexAttribArray(1)

  if (panels.length) gl.uniform1i(uniform('panel'), maps.length)
  const images = maps.concat(panels)
  const textures = images.map(() => gl.createTexture())
  function upload(image, i) {
    gl.activeTexture(gl.TEXTURE0 + i)
    gl.bindTexture(gl.TEXTURE_2D, textures[i])
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR)
    gl.generateMipmap(gl.TEXTURE_2D)
  }
  images.forEach(upload)

  if (!captureRelief(gl, uniform, maps[0], images.length, indices.length)) return
  const [a, b, c, d, e, f, g, h, i] = new Float32Array(data, 0, 9)
  const camera = new DOMMatrix([a, b, c, 0, d, e, f, 0, g, h, i, 0, 0, 0, 0, 1])

  const surface = boardSurface(canvas, lens, vertices, indices, boot)
  const cap = boot && uniform('boot')
  const degrees = 180 / Math.PI
  let matrix = camera, scale = 1
  function draw(angle, dark, press) {
    matrix = new DOMMatrix().rotateSelf(press.tilt * degrees, press.turn * degrees, 0)
      .multiplySelf(camera).rotateSelf(0, angle, 0)
    scale = press.scale
    if (cap) gl.uniform4f(cap, boot.x, boot.y, press.travel, press.led)
    if (panels.length) gl.uniform1i(uniform('panel'), maps.length + Number(dark))
    gl.viewport(0, 0, canvas.width, canvas.height)
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
    gl.uniform2f(framing, 0, scale)
    gl.uniformMatrix4fv(orientation, false, matrix.toFloat32Array())
    gl.drawElements(gl.TRIANGLES, indices.length, gl.UNSIGNED_SHORT, 0)
  }
  return { draw, hit: event => surface(event, matrix, 0, scale) }
}

async function model(name) {
  const response = await fetch(new URL(name + '.mesh.gz', import.meta.url))
  if (!response.ok) throw new Error('Board geometry unavailable')
  return new Response(response.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
}

async function texture(path) {
  const image = new Image()
  image.src = new URL(path, import.meta.url)
  await image.decode()
  return image
}

async function mount(figure) {
  const name = figure.dataset.board
  const lcd = name === 'lcd'
  const faces = lcd ? ['lcd-rear'] : [name + '-face', name + '-rear']
  const [data, maps, panels] = await Promise.all([
    model(name),
    Promise.all(faces.map(face => texture(face + '.webp'))),
    lcd ? Promise.all(['../light/display-approve.png', '../display-approve.png'].map(texture)) : [],
  ])
  const canvas = document.createElement('canvas')
  const boot = name === 'one' && { x: -4.63, y: -5.25 }
  const gpu = renderer(canvas, data, maps, panels, boot)
  if (!gpu) return
  const press = boardPress()
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')

  const button = document.createElement('button')
  button.type = 'button'
  button.className = 'turn-board'
  button.title = 'Press the board, drag to rotate or use the arrow to flip'
  button.setAttribute('aria-label', 'Flip ' + figure.querySelector('figcaption').textContent.trim())
  button.setAttribute('aria-pressed', 'false')
  button.append(canvas)

  let angle = 0, drag, handled = false, frame, last
  function paint() {
    const w = canvas.clientWidth * 2
    const h = canvas.clientHeight * 2
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w
      canvas.height = h
    }
    gpu.draw(angle, document.documentElement.classList.contains('ayu'), press)
    button.setAttribute('aria-pressed', Math.cos(angle * Math.PI / 180) < 0)
  }

  function animatePress(now) {
    press.step(Math.min(now - last, 100))
    last = now
    paint()
    if (press.moving) frame = requestAnimationFrame(animatePress)
  }

  button.onpointerdown = event => {
    if (!event.isPrimary || event.button !== 0) return
    cancelAnimationFrame(frame)
    const point = gpu.hit(event)
    handled = !!point
    press.reset()
    if (point && !reduced.matches) {
      press.start(point)
      last = performance.now()
      frame = requestAnimationFrame(animatePress)
    } else {
      paint()
    }
    drag = { id: event.pointerId, x: event.clientX, start: angle }
    button.setPointerCapture(event.pointerId)
  }
  button.onpointermove = event => {
    if (drag?.id !== event.pointerId) return
    const dx = event.clientX - drag.x
    if (!drag.moved && Math.abs(dx) < 5) return
    if (!drag.moved) {
      drag.moved = handled = true
      cancelAnimationFrame(frame)
      press.reset()
    }
    angle = drag.start + 180 * dx / canvas.clientWidth
    paint()
  }
  button.onpointerup = button.onpointercancel = button.onlostpointercapture = event => {
    if (drag?.id !== event.pointerId) return
    press.release(event.type !== 'pointerup')
    drag = null
  }
  button.onclick = event => {
    if (handled && event.detail) return
    cancelAnimationFrame(frame)
    press.reset()
    const start = angle
    const end = (Math.round(angle / 180) + 1) * 180
    const now = performance.now()
    function flip(time) {
      const t = reduced.matches ? 1 : Math.min(1, (time - now) / 360)
      angle = start + (end - start) * t * t * (3 - 2 * t)
      paint()
      if (t < 1) frame = requestAnimationFrame(flip)
    }
    flip(now)
  }

  const size = new ResizeObserver(paint)
  const theme = new MutationObserver(paint)
  canvas.addEventListener('webglcontextlost', () => {
    cancelAnimationFrame(frame)
    size.disconnect()
    theme.disconnect()
    button.remove()
  })
  figure.prepend(button)
  size.observe(canvas)
  if (lcd) theme.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })
  paint()
}

const visible = new IntersectionObserver(entries => {
  for (const { target, isIntersecting } of entries) {
    if (!isIntersecting) continue
    visible.unobserve(target)
    // An unsupported GPU or a missing texture leaves the static render in place.
    mount(target).catch(error => console.warn('Using the still board render', error))
  }
})
for (const board of document.querySelectorAll('main [data-board]')) visible.observe(board)
