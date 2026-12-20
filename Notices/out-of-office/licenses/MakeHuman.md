# Mesh credits

The fighters use adapted sections of the MakeHuman hm08 base mesh, shape targets and hand weights. The source assets are available under [CC0 1.0 Universal](MakeHuman-CC0.md). See the [upstream license](https://github.com/makehumancommunity/makehuman/blob/a8bc2d54ff0ac92e78ff71431b1023eda42bf482/LICENSE.md) and [data at the source revision](https://github.com/makehumancommunity/makehuman/tree/a8bc2d54ff0ac92e78ff71431b1023eda42bf482/makehuman/data).

Copyright 2020 and 2021 Data Collection AB, Joel Palmius and Jonas Hauquier. Original targets by Manuel Bastioni and MakeHuman contributors.

The mesh modules include data derived from the following files under `makehuman/data`.

- `3dobjs/base.obj` and `rigs/default_weights.mhw`
- `targets/macrodetails/{caucasian-male-young,african-male-young,caucasian-female-young,asian-female-young}.target`
- `targets/head/{head-age-incr,head-fat-incr,head-square}.target`
- `targets/expression/units/caucasian/{eye-left-closure,eye-right-closure,eyebrows-left-down,eyebrows-right-down,mouth-open}.target`

The game uses cropped, triangulated head and hand geometry. Head shapes share an eye line and a joint space. The fingers are posed from their individual joint weights. The data includes local occlusion per vertex. Positions and shape deltas use 30,000 signed integer units per metre. Triangle indices are unsigned 16-bit integers. Occlusion values range from 0 to 255. The runtime creates and shades the hair, features and clothing in 3D.

The game meshes were reduced offline using [meshoptimizer](https://github.com/zeux/meshoptimizer) 1.1.1. The reduction weights the motion of the eyelids and jaw and keeps the same vertex indices across all facial shapes. The resulting head has 629 vertices and 1,229 triangles. A hand has 138 vertices and 266 triangles. The runtime contains the resulting mesh data and has no dependency on the simplifier.
