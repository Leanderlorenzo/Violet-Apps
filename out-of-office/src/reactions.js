import {clamp,mix,smooth} from './scene.js'

// Time is in simulation frames. The first shape is reached during hit-stop.
// The head moves before the sternum, then the hips and the catching foot.
// Wrists are relative to the hips. Ankles are in grounded actor space.
export function reactions(p,ready){
 const catchStep=[-.422,.092,.176,0,.751]
 const toe=[.148,.148,-.141,.445,1.312]
 const catchWeight=p(.752,-.14,.163,1.273,.246,[-.039,.112,.287],[.361,.093,-.204],catchStep,[.277,.169,-.141,.371,1.314])
 const recover=p(.854,-.09,.205,.684,.194,[.188,.579,.127],[.38,.429,-.102],[-.367,.092,.184,0,.65],[.2,.095,-.146,.031,1.26])
 const straight=p(.902,-.035,-.209,.641,-.363,[.138,.497,.239],[.489,.477,-.132])
 const faceBack=p(.857,-.136,-.438,1.019,-.229,[.003,.092,.311],[.429,.174,-.261],[-.386,.092,.181,0,.625],[.179,.298,-.139,.762,1.345])
 const whipped=p(.864,-.047,-.211,1.401,-.26,[.287,.482,.239],[.312,.35,-.362])
 const follow=p(.801,-.122,-.263,1.841,.035,[.371,.317,.063],[.089,.076,-.422],[-.358,.161,.172,.401,.72],toe)
 const lift=p(.961,-.012,-.228,.884,-.473,[.098,.48,.28],[.367,.499,-.239])
 const loose=p(.973,-.044,-.418,.947,-.371,[-.102,.119,.358],[.351,.167,-.292],[-.251,.204,.199,.725,.687],[.17,.142,-.166,.46,1.348])
 // Abdomen retracts first. The chin lags, elbows close on the stomach,
 // and weight drops onto the front leg before the back foot resets.
 const gut=p(.825,-.116,.351,.841,-.093,[.239,.456,.203],[.465,.419,-.098])
 const cramp=p(.731,-.149,.864,1.11,.257,[.312,.264,.109],[.386,.188,-.058],[-.297,.128,.156,.31,.65],[.258,.092,-.126,0,1.283])
 const exhale=p(.684,-.157,1.013,1.278,.329,[.314,.227,.041],[.374,.122,-.026],[-.339,.142,.159,.42,.916],[.214,.093,-.119,0,1.314])
 const cradle=p(.781,-.132,.564,1.033,.218,[.311,.249,.04],[.292,.183,-.049],catchStep,[.165,.092,-.13,0,1.218])
 const wince=p(.79,-.101,.499,1.267,.137,[.256,.175,.145],[.312,.47,-.101])
 const sideFold=p(.742,-.115,.762,1.571,.233,[.317,.131,.069],[.358,.38,-.164],catchStep,toe)
 const chest=p(.877,-.05,-.223,.883,.265,[.119,.478,.271],[.383,.443,-.245])
 const arch=p(.867,-.15,-.371,1.019,.037,[-.176,.203,.341],[.293,.249,-.331],[-.411,.155,.185,.27,.674],toe)
 const buckle=p(.731,-.055,.741,.936,.306,[.217,.41,.241],[.461,.276,-.208])
 const slip=p(.796,.039,-.174,.488,.067,[-.052,.522,.318],[.464,.606,-.207],[-.183,.204,.171,.855,.732],[.556,.142,-.141,-.219,1.314])
 return {
  face:[[0,straight],[2,straight],[6,faceBack],[9,faceBack],[14,catchWeight],[19,recover],[24,ready]],
  cheek:[[0,whipped],[2,whipped],[6,follow],[9,follow],[15,catchWeight],[21,recover],[26,ready]],
  chin:[[0,lift],[2,lift],[6,loose],[10,loose],[16,catchWeight],[24,ready]],
  gut:[[0,gut],[2,gut],[6,cramp],[10,exhale],[14,exhale],[21,cradle],[25,cradle],[35,recover],[42,ready]],
  ribs:[[0,wince],[2,wince],[6,sideFold],[12,sideFold],[17,cradle],[23,recover],[26,ready]],
  chest:[[0,chest],[2,chest],[6,arch],[9,arch],[16,catchWeight],[24,recover],[31,recover],[42,ready]],
  down:[[0,buckle],[3,buckle],[7,exhale],[14,cradle],[24,ready]],
  leg:[[0,slip],[4,slip],[10,faceBack],[16,catchWeight],[24,ready]]
 }
}

export function react(f,base,sample,blend){
 const t=Math.max(0,f.life-f.impactAt),zone=f.reaction
 const air=f.action==='thrown'
 if(air&&t>=12)return base
 const old=f.previousPose||base
 const end=f.action==='fold'?42:f.action==='twist'?26:24
 const length=zone==='gut'||zone==='chest'?42:zone==='cheek'||zone==='ribs'?26:24
 const q=sample(zone,t<8||air?t:8+(t-8)*(length-8)/(end-8))
 const p=blend(old,q,mix(air?.52:.414,1,smooth(t/3)))
 const side=f.bendSide
 // A hook and a rib shot rotate through the contact, then unwind.
 const turn=zone==='cheek'?.91:zone==='ribs'?.667:.104
 p[3]-=turn*(1-side)*(.581+.419*smooth(t/4))*(1-smooth((t-8)/11))
 if(!air){
  // Keep a supporting foot in world space while the pelvis recoils.
  for(let j=7;j<=8;j++){
   const a=old[j],shoe=p[j]
   const plant=(1-smooth((t-(j===7?1:4))/(j===7?5:7)))*clamp((.19-a[1])/.082)
   shoe[0]=mix(shoe[0],a[0]-(f.x-f.impactX)*f.face/f.rig.size,plant)
   for(let i=1;i<5;i++)shoe[i]=mix(shoe[i],a[i],plant)
  }
  return p
 }
 return blend(p,base,smooth((t-3)/9))
}
