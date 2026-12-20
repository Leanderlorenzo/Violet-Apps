// Shared red lake, ochre and chalk ramps. Three scales of pigment drift
// through the moving geometry. The short bands keep the exposure changes
// visible while the wash between them breaks up hard-edged plastic facets.
export const pigment = `
 uniform highp sampler3D salt;
 float dab(vec3 p){return texture(salt,p/64.).r-.5;}
 float wash(vec3 p){
    float a=dab(p);
    vec3 q=p.yzx*2.17+vec3(7.11,-.41,1.79)*a;
    return a+.52*dab(q)+.26*dab(q.zxy*2.14);
 }
 vec3 flame(float t,float d){
    vec3 col=mix(vec3(.386,.069,.054),vec3(.88,.144,.046),smoothstep(.0,.22,t));
    col=mix(col,vec3(1.,.357,.067),smoothstep(.205,.365,t+.053*d));
    col=mix(col,vec3(1.,.625,.117),smoothstep(.35,.595,t));
    col=mix(col,vec3(1.,.866,.378),smoothstep(.548,.726,t-.069*d));
    col=mix(col,vec3(1.,.987,.809),smoothstep(.719,1.,t));
    return col+vec3(.091,.132,.087)*d;
 }
`

export const burn = `
 ${pigment}
 uniform float time;
 varying vec3 pos;
 varying float h;
 void main(){
    float beat=floor(time*16.);
    vec3 p=pos*vec3(4.7,5.2,2.93)+vec3(.12,-.26,.59)*beat;
    float fold=wash(p);
    float dry=dab(p*vec3(4.16,3.75,1.68)+1.38*fold);
    float curl=wash(p*vec3(1.61,1.36,.61)+vec3(2.,.7,.11)*fold);
    float t=h+.37*fold+.23*curl+.14*dry-.069;
    if(t<.11 && h<.6 && t+.37*dry<.019)discard;
    vec3 c=flame(t,dry+.29*curl);
    c+=vec3(.062,.139,.083)*smoothstep(.21,.46,curl+dry)*smoothstep(.26,.43,t);
    gl_FragColor=vec4(c,.926);
 }`

export const bloomVertex = `
 varying vec3 local,world,ink,norm;
 void main(){
    vec3 p=position;
    float f=instanceColor.g;
    float ripple=sin(4.4*p.x+f)*sin(5.6*p.z-1.4*f)+sin(6.6*p.y+f)*.69;
    float rolls=sin(9.*p.x+f)*sin(11.*p.y-.6*f)*cos(9.*p.z+f);
    vec3 q=p*(1.+.073*ripple+.089*rolls+.024*sin(18.*p.x-12.*p.z+f));
    local=p; ink=instanceColor;
    world=(instanceMatrix*vec4(q,1.)).xyz;
    norm=normalize(mat3(instanceMatrix)*p);
    gl_Position=projectionMatrix*viewMatrix*vec4(world,1.);
 }`

export const bloomPaint = `
 ${pigment}
 uniform float twilight;
 varying vec3 local,world,ink,norm;
 void main(){
    vec3 n=normalize(norm);
    float f=ink.g;
    vec3 p=local*3.1+vec3(.32*f,-.46*f,1.372*f);
    float field=wash(p);
    float dry=dab(p*6.92+field);
    float face=abs(dot(n,normalize(cameraPosition-world)));
    float light=dot(n,vec3(-.652,.749,.113));
    float shelf=light*.44+.13*n.y+.39*field+.102*dry;
    float rim=1.-smoothstep(.01,.38,face+field*.34);
    if(face+.39*field+.12*dry<.04) discard;
    if(ink.b>1.5){
      vec3 dust=mix(vec3(.541,.31,.19),vec3(.918,.679,.407),smoothstep(-.46,.12,shelf));
      dust=mix(dust,vec3(1.,.884,.671),smoothstep(.084,.43,shelf));
      dust+=.112*dry+.074*field;
      dust=mix(dust,vec3(.064,.14,.242)+.125*shelf,ink.r);
      gl_FragColor=vec4(dust,.856);
      return;
    }
    float pale=clamp(-ink.b,0.,1.);
    float glow=max(ink.b,0.);
    float lower=clamp(.51-.64*n.y,0.,1.);
    float t=ink.r+.61*field+.098*dry-.178*n.y-.105*rim;
    vec3 ash=mix(vec3(.137,.109,.138),vec3(.362,.32,.336),smoothstep(-.49,.032,shelf));
    ash=mix(ash,vec3(.584,.562,.535),smoothstep(.023,.47,shelf));
    vec3 steam=mix(vec3(.371,.377,.411),vec3(.716,.719,.71),smoothstep(-.53,.03,shelf));
    steam=mix(steam,vec3(.963,.93,.863),smoothstep(.014,.29,shelf));
    steam+=vec3(.094,.095,.098)*smoothstep(.339,.541,shelf);
    ash=mix(ash,steam,pale);
    ash*=1.-twilight*(.49-.23*glow);
    ash+=vec3(.71,.259,.047)*lower*(glow+.14*pale)*(.83+.28*field);
    ash+=vec3(.317,.22,.122)*rim*max(.0,light+.56);
    ash+=.092*dry+.077*field;
    float orange=smoothstep(-.091,.119,t);
    vec3 col=mix(ash,flame(t,dry),orange);
    col+=vec3(.22,.052,.005)*exp(-abs(t)*8.)*glow;
    gl_FragColor=vec4(col,mix(.794,.91,smoothstep(-.19,.12,t)));
 }`
