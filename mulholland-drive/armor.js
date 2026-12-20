// Additional bodywork shares the original crumple mesh and paint shading.
export function equipment(b, heavy, w, l, h, top, paint) {
  const steel = 0x474841,
    tire = 0x1c1b1e,
    light = 0xdad5b8,
    ink = 0x23232a
  if (!heavy) {
    for (let s of [-1, 1]) {
      b.box(s * 0.914, 1.014, 0.418, 0.102, 0.058, 2.15, 0xc4a875, 8)
      b.box(0.365 * s, top + 0.104, 1.26, 0.088, 0.092, 1.41, ink)
      b.tube([s * 0.58, top + 0.08, 1.82], [s * 0.61, top + 0.85, 2.05], 0.024, 0.006, ink)
      b.box(0.39 * s, 0.78, -l - 0.023, 0.23, 0.062, 0.053, s < 0 ? 0xff3329 : 0x244aff, s < 0 ? 10 : 11)
    }
    // Cross rails, grille guard and a push bumper on the interceptors.
    for (let z of [0.64, 1.68]) b.box(0, top + 0.17, z, 1.41, 0.061, 0.073, steel, 8)
    for (let y of [0.53, 0.89]) b.box(0, y, -l - 0.176, 1.73, 0.073, 0.092, ink)
    return
  }
  b.box(0, 0.465, -l - 0.082, w * 2 + 0.09, 0.238, 0.24, steel)
  b.box(0, 0.384, l + 0.065, w * 2, 0.174, 0.193, steel)
  b.box(0, h + 0.06, -1.78, 0.986, 0.1, 0.754, 0x484b38)
  for (let j = 0; j < 7; j++) b.box(0, h + 0.111, -2.074 + j * 0.086, 0.874, 0.025, 0.036, ink)
  for (let j = -4; j <= 4; j++) b.box(0.116 * j, 0.932, -l - 0.047, 0.059, 0.421, 0.065, steel)
  for (let y of [0.66, 1.135]) b.box(0, y, -l - 0.112, 1.92, 0.068, 0.08, tire)
  b.box(0, h - 0.283, -l - 0.141, 0.65, 0.091, 0.04, light, 28)
  // Bevels along the roof and inset armor panels around narrow glass.
  for (let side of [-1, 1]) {
    const x = w * side
    for (let j = 0; j < 2; j++) {
      let z = -0.34 + j * 0.934
      b.box(x, 0.899, z, 0.108, 0.749, 0.91, 0x454739)
      b.box(x * 1.036, 0.947, z, 0.054, 0.601, 0.838, paint)
      b.box(x * 1.069, 1.136, z + 0.263, 0.053, 0.064, 0.17, steel)
      for (let k of [-1, 1]) b.box(x * 1.065, 0.89 + 0.23 * k, z - 0.307, 0.059, 0.06, 0.061, 0xb1a783, 8)
    }
    b.box(x, 0.438, 0.172, 0.27, 0.133, 2.01, steel)
    b.box(0.874 * x, top - 0.134, 0.614, 0.123, 0.276, 2.842, paint)
    b.box(0.9 * x, 1.575, 1.665, 0.14, 0.66, 1.204, paint)
    for (let z of [-0.562, 0.154, 1.1]) b.box(0.892 * x, 1.635, z, 0.118, 0.67, 0.124, paint)
    for (let z of [-1.709, 1.709]) {
      b.box(x, 1.09, z, 0.34, 0.176, 1.19, paint)
      b.box(x * 1.04, 1.007, z, 0.252, 0.051, 1.2, steel)
    }
    b.tube([0.79 * x, top + 0.054, 2.01], [0.819 * x, top + 1.12, 2.402], 0.023, 0.007, steel)
    b.box(0.71 * x, top + 0.099, 0.637, 0.125, 0.098, 2.82, 0x47493c)
    b.box(0.738 * x, 0.83, -l - 0.06, 0.338, 0.182, 0.118, light, 28)
    b.box(0.89 * x, 0.73, l + 0.042, 0.136, 0.194, 0.091, 0xb42016, 12)
    b.box(0.692 * x, top + 0.178, -0.563, 0.23, 0.106, 0.172, 0xffbf62, 30)
  }
  b.tube([0, h + 0.03, -1.137], [0, top + 0.043, -0.711], 0.068, 0.076, paint, 0, 5)
  b.box(0, top + 0.111, -0.49, 1.37, 0.164, 0.182, steel)
  b.box(0, top + 0.142, -0.594, 0.989, 0.093, 0.073, light, 28)
  b.tube([0, top + 0.05, 0.465], [0, top + 0.194, 0.465], 0.568, 0.521, 0x3b3f34, 0, 10)
  b.tube([0, top + 0.193, 0.465], [0, top + 0.236, 0.465], 0.438, 0.446, 0x89886d, 0, 10)
  b.box(0.018, top + 0.28, 0.453, 0.44, 0.07, 0.053, ink)
  for (let z of [1.33, 1.62, 1.91]) b.box(0, top + 0.09, z, 1.29, 0.084, 0.13, 0x525742)
  // Spare mounted on the rear door.
  b.tube([0, 1.291, l - 0.36], [0, 1.291, l + 0.124], 0.476, 0.459, tire, 0, 12)
  b.tube([0, 1.291, l + 0.118], [0, 1.291, l + 0.142], 0.303, 0.29, paint, 0, 10)
}
