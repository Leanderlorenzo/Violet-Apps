// Integrate the storm in world space from the lens, through the convoy and
// out past the dunes. Store four distances per ray. The ink pass can then
// stop at every panel, wheel or particle using the full-resolution depth.
export function blowingSand(T, uni, mobile, camera, postCam) {
  const target = new T.WebGLRenderTarget(2, 2, { count: 2, depthBuffer: false })
  const volume = new T.Scene()
  const lens = { value: new T.Matrix4() }
  const range = { value: 1 }
  const density = uni.dustLoad
  const layer = new T.ShaderMaterial({
    glslVersion: T.GLSL3,
    depthTest: false,
    depthWrite: false,
    uniforms: { ...uni, lens, range, density, origin: { value: camera.position } },
    vertexShader: `
      uniform mat4 lens;
      out vec3 ray;
      void main(){
        ray=(lens*vec4(position.xy,0.,1.)).xyz;
        gl_Position=vec4(position.xy,0.,1.);
      }
    `,
    fragmentShader: `
      precision highp sampler3D;
      uniform sampler3D salt;
      uniform vec3 origin,squallLight;
      uniform vec4 thermal,blast;
      uniform float time,range,density;
      in vec3 ray;
      layout(location=0) out vec4 cover;
      layout(location=1) out vec4 light;
      float noiseAt(vec3 p){return texture(salt,p/64.).r-.5;}
      void main(){
        // Broad rotating billows advect with the wind. Faster ribbons of
        // grit shear across their leading faces at a different altitude.
        float pass=time*.83;
        vec3 drift=vec3(13.6,1.31,-5.3)*time;
        float pulse=.5+.5*sin(2.54*pass+.65*sin(pass*3.11));
        cover=vec4(0.);light=vec4(0.);
        float trans=1.;
        float scatter=0.;
        for(int i=0;i<16;i++){
          float f=(float(i)+.5)*.09375;
          vec3 world=origin+ray*(range*f);
          vec3 s=(world-drift)*vec3(.079,.149,.071);
          float curl=noiseAt(s*.69+vec3(.0,.11*time,.0));
          s.xy+=vec2(.79,1.04)*curl;
          s.y+=.31*sin(.78*s.x+1.9*curl);
          float billow=noiseAt(s)+.68*curl;
          float detail=noiseAt(s*2.67+vec3(-.29,.24,.05)*time);
          float ribbon=noiseAt(s*vec3(3.3,8.8,4.6)+billow*1.9+vec3(-1.,.37,.13)*time);
          float froth=noiseAt(s*vec3(9.4,24.,17.1)+ribbon*1.76+vec3(-.71,.35,.27)*time);
          float cloud=smoothstep(-.19,.38,billow+.52*detail+.31*ribbon+.16*froth);
          float streak=smoothstep(.12,.52,ribbon+.68*detail+billow*.69);
          float band=smoothstep(.93,1.44,f);
          float grit=.047+cloud*cloud*.91+.231*streak;
          float thickness=mix(.14+.252*pulse,1.52,band);
          float extinction=density*(grit*thickness+.145*band)*length(ray);
          // Unlit cores, hot edges and intermittent backlighting through the grit.
          float lip=1.-smoothstep(.04,.14,abs(cloud-.73));
          float shine=.473-.76*billow+.44*detail+.41*ribbon+.27*froth+.17*lip+.113*sin(s.y+.51*s.x);
          vec3 offset=world-thermal.xyz;
          offset.y*=.25;
          float glow=thermal.w*exp(-.171*length(offset))+.6*blast.w*exp(-.24*distance(world,blast.xyz));
          shine+=glow*.51+squallLight.z*(.29+.22*cloud);
          float stop=1.-exp(-extinction);
          scatter+=trans*stop*clamp(shine,.03,1.);
          trans*=1.-stop;
          if(i%4==3){
            cover=vec4(cover.yzw,1.-trans);
            light=vec4(light.yzw,scatter);
          }
        }
      }
    `,
  })
  const plane = new T.Mesh(new T.PlaneGeometry(2, 2), layer)
  plane.frustumCulled = false
  volume.add(plane)
  return {
    uniforms: {
      veil: { value: target.textures[0] },
      sunlit: { value: target.textures[1] },
      density,
      liftVeil: uni.liftVeil,
      range,
      twilight: uni.twilight,
      squallLight: uni.squallLight,
    },
    resize(w, h) {
      const scale = Math.min(mobile ? 0.34 : 0.43, Math.sqrt((mobile ? 68000 : 148000) / (w * h)))
      target.setSize(Math.max(2, Math.round(w * scale)), Math.max(2, Math.round(h * scale)))
    },
    draw(renderer) {
      const x = T.MathUtils.clamp((uni.gale.value - 0.36) / 0.64, 0, 1)
      density.value = x * x * (3 - 2 * x)
      if (density.value < 0.001) return
      lens.value.copy(camera.matrixWorld).setPosition(0, 0, 0).multiply(camera.projectionMatrixInverse)
      range.value = Math.max(10, camera.position.distanceTo(uni.centre.value))
      renderer.setRenderTarget(target)
      renderer.render(volume, postCam)
    },
  }
}

export const extinction = `
uniform sampler2D veil,sunlit;
uniform float density,range,twilight,liftVeil;
uniform vec3 squallLight;
vec3 throughStorm(vec3 c,vec2 uv,float z){
 if(density<.001||z<.5)return c;
 vec4 weights=clamp(vec4(z/(range*.375))-vec4(0.,1.,2.,3.),0.,1.);
 weights.xyz-=weights.yzw;
 float dust=dot(texture2D(veil,uv),weights);
 float light=dot(texture2D(sunlit,uv),weights)/max(.004,dust);
 float farBank=smoothstep(1.08,1.84,z/range);
 dust+=density*farBank*(1.-dust)*.97;
 vec3 bank=mix(vec3(.368,.103,.049),vec3(.997,.551,.209),smoothstep(.01,.96,light));
 bank+=vec3(.062,.037,.032)*smoothstep(.21,.71,light);
 bank+=vec3(.027,.011,.005)*smoothstep(-.16,.16,sin(light*37.7));
 bank=mix(bank,bank*vec3(.59,.63,.93),twilight*.8);
 bank+=squallLight.z*vec3(.29,.21,.13);
 // The hottest updraft thins the near dust while the far wall stays opaque.
 dust*=1.-.64*liftVeil*(1.-smoothstep(.94,1.29,z/range));
 return mix(c,bank,dust);
}
`
