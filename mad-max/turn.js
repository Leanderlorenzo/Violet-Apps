// The Out of Office prompt, reduced to a control. Its three hand-drawn poses,
// 162-tick cycle and tilted handset are shared by Violet and the offline build.
export function turnControl(parent, change) {
  const button = document.createElement('button')
  button.type = 'button'
  button.className = 'madmax-turn'
  const icon = document.createElement('canvas')
  icon.width = icon.height = 108
  icon.setAttribute('aria-hidden', 'true')
  button.append(icon)
  parent.append(button)
  const reduce = matchMedia('(prefers-reduced-motion: reduce)')
  let wide = false,
    timer = 0,
    start = performance.now(),
    last = -1
  const gl = icon.getContext('webgl2', { alpha: true, antialias: true, preserveDrawingBuffer: true })
  // Small, static batches of tubes and rounded joints. The main game and the
  // phone display can run at different resolutions without sharing a canvas.
  function prepare() {
    const program = gl.createProgram()
    function shader(type, source) {
      const unit = gl.createShader(type)
      gl.shaderSource(unit, '#version 300 es\n' + source)
      gl.compileShader(unit)
      gl.attachShader(program, unit)
      gl.deleteShader(unit)
    }
    shader(
      gl.VERTEX_SHADER,
      `
      layout(location=0) in vec4 point;
      uniform vec4 phone;
      uniform vec3 arrows;
      out vec3 ink;
      mat2 rot(float t) {return mat2(cos(t),sin(t),-sin(t),cos(t));}
      void main(){
        vec3 p=point.xyz;
        if(point.w<1.5) {
          p.xz=rot(-phone.y)*p.xz;
          p.yz=rot(phone.x)*p.yz;
          p.xy=rot(phone.z)*p.xy*phone.w;
        } else p.xy=rot(arrows.x)*vec2(arrows.z*p.x,p.y)*arrows.y;
        ink=mod(point.w,2.)<.5 ? vec3(1.,.992,.973) : vec3(.85,.875,.863);
        gl_Position=vec4(p.xy/141.,-p.z/175.,1.);
      }`,
    )
    shader(
      gl.FRAGMENT_SHADER,
      `precision mediump float;
      in vec3 ink;out vec4 color;void main(){color=vec4(ink,1.);}`,
    )
    gl.linkProgram(program)
    gl.useProgram(program)
    gl.enable(gl.DEPTH_TEST)
    const points = []
    let kind
    function tri(a, b, c) {
      points.push(...a, kind, ...b, kind, ...c, kind)
    }
    function strip(a, b) {
      for (let n = 1; n < a.length; n++) {
        tri(a[n - 1], b[n - 1], b[n])
        tri(a[n - 1], b[n], a[n])
      }
    }
    function stroke(line, r, z) {
      const circle = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => [
        Math.cos((i * 2 * Math.PI) / 7) * r,
        Math.sin((i * 2 * Math.PI) / 7) * r,
      ])
      for (const [j, [x, y]] of line.entries()) {
        const ring = (a) =>
          circle.map(([u, v]) => [x + u * Math.cos(a), y + v * Math.cos(a), z + r * Math.sin(a)])
        let prev = ring(-Math.PI / 2)
        for (let k = 1; k <= 4; k++) {
          const next = ring(((k - 2) * Math.PI) / 4)
          strip(prev, next)
          prev = next
        }
        if (!j) continue
        const [a, b] = line[j - 1],
          angle = Math.atan2(y - b, x - a)
        const end = (m, n) =>
          circle.map(([u, v]) => [m - u * Math.sin(angle), n + u * Math.cos(angle), z + v])
        strip(end(x, y), end(a, b))
      }
    }
    for (let pose = 1; pose <= 3; pose++) {
      let seed = pose * 1193
      const rand = () => (seed = (seed * 16807) % 2147483647) / 1073741824 - 1
      function draw(line, r, part = 0) {
        const jitter = (d) => line.map(([x, y]) => [x + d * rand(), y + d * rand()])
        kind = part
        stroke(jitter(0.65), r, 0)
        kind = part + 1
        stroke(jitter(1.83), r * 0.45, -0.55)
      }
      draw(
        [
          [-7, 66],
          [-23, 66],
          [-30, 65],
          [-34, 61],
          [-35, 54],
          [-34, -4],
          [-35, -55],
          [-34, -62],
          [-30, -66],
          [-23, -67],
          [9, -66],
          [26, -66],
          [32, -64],
          [35, -58],
          [35, -29],
          [34, 17],
          [34, 58],
          [32, 64],
          [27, 67],
          [8, 67],
          [-20, 65],
        ],
        5,
      )
      draw(
        [
          [-7, 55],
          [6, 56],
        ],
        4.1,
      )
      draw(
        [
          [-10, -55],
          [10, -54],
        ],
        3.7,
      )
      draw(
        [
          [-19, 16],
          [-6, 31],
        ],
        3.25,
      )
      draw(
        [
          [-14, 6],
          [5, 27],
        ],
        3.25,
      )
      for (const sign of [1, -1]) {
        const flip = (list) => list.map(([x, y]) => [sign * x, sign * y])
        const arc = Array.from({ length: 14 }, (_, i) => {
          const u = i / 13,
            v = 1 - u
          return [
            101 * v ** 3 + 327 * v * v * u + 195 * v * u * u + 8 * u ** 3,
            v ** 3 + 156 * v * v * u + 294 * v * u * u + 99 * u ** 3,
          ]
        })
        draw(flip(arc), 4.8, 2)
        draw(
          flip([
            [31, 121],
            [7, 99],
            [19, 89],
            [34, 79],
          ]),
          4.9,
          2,
        )
      }
    }
    const buffer = gl.createBuffer()
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer)
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(points), gl.STATIC_DRAW)
    gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 0, 0)
    gl.enableVertexAttribArray(0)
    return {
      phone: gl.getUniformLocation(program, 'phone'),
      arrows: gl.getUniformLocation(program, 'arrows'),
      count: points.length / 12,
    }
  }
  let batch = gl && prepare()
  const smooth = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t * t * (3 - 2 * t))
  function paint() {
    clearTimeout(timer)
    if (document.hidden || !button.isConnected || !batch) return
    const age = (performance.now() - start) / 1000
    const t = reduce.matches ? 0.61 : (age % 2.7) / 2.7
    const c = smooth((t - 0.105) / 0.34),
      wave = Math.sin(Math.PI * c),
      reset = t >= 0.902
    const size = reset ? smooth((t - 0.902) / 0.072) : 1 - smooth((t - 0.83) / 0.072)
    const pose = reduce.matches ? 0 : Math.floor(age * 6.9) % 3
    const hold = t < 0.105 || (t > 0.445 && t < 0.81) || t > 0.991
    if (!hold || pose !== last) {
      const angle = ((reset ? 0 : c) * Math.PI) / 2 - 0.104 * Math.sin(Math.PI * c * 2)
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
      gl.uniform4f(
        batch.phone,
        -0.07 - 0.21 * wave,
        -0.12 + 0.31 * wave,
        wide ? Math.PI / 2 - angle : angle,
        size,
      )
      gl.uniform3f(
        batch.arrows,
        (wide ? -1 : 1) * 0.28 * (c - smooth((t - 0.81) / 0.181)),
        1 + 0.055 * wave,
        wide ? -1 : 1,
      )
      gl.drawArrays(gl.TRIANGLES, batch.count * pose, batch.count)
      last = hold ? pose : -1
    }
    if (!reduce.matches) timer = setTimeout(paint, hold ? 65 : 33)
  }
  const refresh = () => {
    last = -1
    paint()
  }
  const update = (value) => {
    wide = value
    button.title = wide ? 'Return to portrait' : 'Rotate to landscape'
    button.setAttribute('aria-label', button.title)
    button.setAttribute('aria-pressed', String(wide))
    start = performance.now()
    refresh()
  }
  icon.onwebglcontextrestored = () => {
    batch = prepare()
    refresh()
  }
  icon.onwebglcontextlost = (e) => {
    e.preventDefault()
    batch = null
    clearTimeout(timer)
  }
  if (!gl) button.textContent = '↶'
  // Keep keyboard focus and the current run inside the game on a mouse click.
  button.onpointerdown = (e) => e.preventDefault()
  button.onmousedown = (e) => e.preventDefault()
  button.onclick = (e) => {
    e.stopPropagation()
    change(!wide)
  }
  reduce.addEventListener('change', refresh)
  document.addEventListener('visibilitychange', refresh)
  update(false)
  return {
    button,
    update,
    destroy() {
      clearTimeout(timer)
      reduce.removeEventListener('change', refresh)
      document.removeEventListener('visibilitychange', refresh)
      icon.onwebglcontextlost = icon.onwebglcontextrestored = null
      gl?.getExtension('WEBGL_lose_context')?.loseContext()
      button.remove()
    },
  }
}
