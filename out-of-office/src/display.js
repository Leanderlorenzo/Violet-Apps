import * as T from 'three'

// Sample the world as a video signal. Reconstruction is done before the HUD,
// so the picture has a finite line resolution even on a high-DPI display.
// The original 1210 px capture has a measured fundamental of 170 lines.
export function display(renderer){
 // The blue fighter writes a mask for its own bones. Keep depth
 // available to the CRT filter while sharing the same 24+8 buffer.
 const depthTexture=new T.DepthTexture(2,2,T.UnsignedInt248Type)
 depthTexture.format=T.DepthStencilFormat
 const target=new T.WebGLRenderTarget(2,2,{
  minFilter:T.LinearFilter,magFilter:T.LinearFilter,generateMipmaps:false,
  colorSpace:T.SRGBColorSpace,stencilBuffer:true,depthTexture
 })
 const lens=new T.Camera(),stage=new T.Scene()
 const uniforms={
  signal:{value:target.texture},zMap:{value:target.depthTexture},
  source:{value:new T.Vector2()},lines:{value:170},pitch:{value:1}
 }
 const material=new T.ShaderMaterial({
  depthTest:false,depthWrite:false,toneMapped:false,uniforms,
  vertexShader:`
  varying vec2 tc;
  void main(){tc=position.xy*.5+.5;gl_Position=vec4(position.xy,0.,1.);}`,
  fragmentShader:`
  varying vec2 tc;
  uniform sampler2D signal,zMap;
  uniform vec2 source;
  uniform float lines,pitch;
  float nearSurface(vec2 uv,float centre,vec2 radius){
    vec2 d=radius/source;
    float a=(centre-texture2D(zMap,uv+d).x)*57.9;
    float b=(centre-texture2D(zMap,uv-d).x)*57.9;
    // Reject flat slopes, particularly the steeply projected carpet.
    return smoothstep(.014,.087,min(a,.32)+min(b,.32))*
       (1.-smoothstep(.24,.67,min(abs(a),abs(b))));
  }
  void main(){
    vec2 pos=tc*source;
    vec2 f=fract(pos-.5);
    vec2 uv=(pos+.39*f*(1.-f)*(2.*f-1.))/source;
    vec2 dx=vec2(.54/source.x,0.);
    vec3 mid=texture2D(signal,uv).rgb;
    vec3 l=texture2D(signal,uv-dx).rgb,r=texture2D(signal,uv+dx).rgb;
    float z=texture2D(zMap,uv).x;
    float corner=nearSurface(uv,z,vec2(1.8,.0))+
      nearSurface(uv,z,vec2(0.,1.8))+
      nearSurface(uv,z,vec2(2.8,2.8))+nearSurface(uv,z,vec2(-2.8,2.8));
    vec3 rgb=mid*vec3(.78,.82,.78)+l*vec3(.155,.09,.065)+r*vec3(.065,.09,.155);
    rgb*=1.-.121*corner;
    vec2 d=2.*tc-1.;
    float falloff=1.-.079*dot(d,d);
    rgb*=falloff;
    rgb=mix(vec3(dot(rgb,vec3(.243,.682,.075))),rgb,.657);
    rgb=clamp(rgb,0.,1.);
    vec3 c=mix(12.92*rgb,1.055*pow(rgb,vec3(1./2.4))-.055,step(.0031308,rgb));
    // Beam profile, phosphor triads and stable signal grain. Filter the
    // carrier on small phone panels to keep it from beating against pixels.
    float line=cos(6.2831853*(tc.y*lines));
    float intensity=dot(c,vec3(.25,.66,.09));
    float scan=(.036+.012*(1.-intensity))*pitch;
    float grain=fract(52.982*fract(dot(floor(pos),vec2(.06711056,.00583715))))-.5;
    vec3 mask=cos(2.0943951*(gl_FragCoord.x+vec3(0.,1.,2.)));
    // Quantize in the signal grid before the CRT beam. All three
    // channels use the same threshold to keep greys neutral.
    vec2 cell=mod(floor(pos),2.);
    float threshold=(cell.x*2.+cell.y*3.-cell.x*cell.y*4.+.5)*.25;
    c=mix(c,floor(c*31.+threshold)/31.,.34);
    c*=1.-scan*(.47+.95*line)+.018*mask*pitch;
    c+=grain*.016;
    // Preserve the brightest white bone highlights through the CRT pass.
    float white=smoothstep(.977,.998,min(mid.r,min(mid.g,mid.b)));
    gl_FragColor=vec4(mix(c,vec3(1.),white),1.);
  }`
 })
 const shape=new T.BufferGeometry()
 shape.setAttribute('position',new T.Float32BufferAttribute([-1,-1,0,3,-1,0,-1,3,0],3))
 const screen=new T.Mesh(shape,material)
 screen.frustumCulled=false;stage.add(screen)
 function resize(){
  const {width:w,height:h}=renderer.domElement
  const factor=Math.min(1,446/h,928/w)
  target.setSize(Math.round(w*factor),Math.round(h*factor))
  uniforms.source.value.set(target.width,target.height)
  uniforms.lines.value=Math.min(170,Math.floor(h*.346))
  uniforms.pitch.value=T.MathUtils.smoothstep(h,264,604)
 }
 return {
  resize,
  begin(){renderer.setRenderTarget(target)},
  end(){renderer.setRenderTarget(null);renderer.render(stage,lens)}
 }
}
