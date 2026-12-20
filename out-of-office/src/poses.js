import {react,reactions} from './reactions.js'
import {ground} from './route.js'
import {clamp,mix,smooth,PI,TAU} from './scene.js'
const back=[-.281,.099,.181,.047,.514],front=[.284,.092,-.127,0,1.31]
const hand=[.112,.214,.267],lead=[.45,.349,-.104]
const stance=(h=.893,x=-.011,l=.117,t=.638,n=.096,a=hand,b=lead,c=back,d=front)=>[h,x,l,t,n,a,b,c,d]
const ready=stance(.923,-.012,.075,.991,.034), duck=stance(.831,-.081,.24,.537,.119,[.121,.283,.262],[.447,.394,-.056])
const plant=[-.25,.092,.129,0,.55],lunge=[.4,.092,-.082,0,1.49]
// Snap off the front foot, recoil into a higher thrust, then pivot on
// the ball of the lead foot before the rear heel travels through.
const sit=stance(.856,-.087,.158,.381,.098,[.196,.575,.221],[.425,.508,-.037],plant,[.207,.129,-.106,.402,1.272])
const chamber=stance(.912,-.115,-.096,.884,.072,[.143,.584,.206],[.438,.475,-.063],plant,[.241,.574,-.076,.643,1.437])
const jabFoot=stance(.918,-.059,-.158,.996,.068,[.139,.586,.203],[.377,.488,-.124],plant,[.494,.688,-.066,.306,1.364])
const snap=stance(.919,.014,-.254,1.146,.171,[-.101,.236,.294],[.342,.498,-.179],plant,[1.044,1.027,.039,-.485,1.457])
const snapEnd=stance(.926,-.034,-.233,1.047,.121,[-.078,.193,.279],[.346,.373,-.154],plant,[.95,1.041,-.024,-.483,1.461])
const brace=stance(.863,-.047,.081,.733,.119,[.212,.531,.21],[.413,.441,-.126],[-.196,.096,.181,.043,.844],[.275,.132,-.091,.248,1.39])
const shove=stance(.918,.023,-.102,1.043,.086,[.178,.628,.225],[.326,.593,-.164],[-.151,.108,.153,.135,.551],[.289,.863,-.059,.878,1.344])
const thrust=stance(.931,.043,-.257,1.119,.101,[-.041,.418,.263],[.373,.503,-.155],[-.151,.093,.153,0,.335],[.608,1.07,-.04,.04,1.362])
const drive=stance(.944,.104,-.419,1.184,.187,[-.276,.216,.287],[.29,.492,-.178],[-.109,.093,.153,0,.113],[1.01,1.25,.047,-.864,1.462])
const windBack=stance(.941,.019,-.207,.849,.083,[-.048,.391,.274],[.316,.489,-.082],[-.151,.092,.153,0,.246],[.338,.773,-.036,.472,1.357])
const pivot=stance(.853,.082,.226,1.756,.126,[.429,.445,.164],[.146,.528,-.237],[-.135,.176,.213,.748,1.157],[.203,.092,-.115,0,.274])
const coil=stance(.9,.123,-.178,2.342,.113,[.314,.473,.206],[-.318,.422,-.22],[.277,.754,.34,1.11,.963],[.177,.092,-.128,0,-.476])
const highKnee=stance(.935,.123,-.401,2.226,.264,[.149,.415,.274],[-.546,.292,-.102],[.578,1.089,.279,.024,1.203],[.177,.092,-.128,0,-.809])
const heel=stance(.951,.116,-.606,2.164,.357,[.141,.495,.283],[-.698,.145,-.126],[.939,1.478,.096,-.691,1.543],[.177,.092,-.128,0,-.826])
const through=stance(.942,.116,-.611,2.41,.298,[-.034,.39,.296],[-.703,.101,-.124],[.89,1.411,-.064,-.554,1.602],[.177,.092,-.128,0,-.848])
const pull=stance(.914,.106,-.233,1.89,.125,[.2,.419,.247],[-.219,.223,-.271],[.301,.665,.241,.733,1.266],[.177,.092,-.128,0,.087])
const setDown=stance(.819,.048,.19,1.091,.192,[.327,.469,.186],[.32,.379,-.141],[-.18,.167,.208,.57,.786],[.177,.092,-.128,0,.775])
// A lead straight coils across the back foot. Leave the other fist by
// the cheek. The shoulders trade places as the next shot fires.
const drawLead=stance(.864,-.078,.114,1.201,.113,[.235,.501,.213],[.357,.407,-.187],back,[.25,.127,-.141,.162,1.287])
const jab=stance(.921,.046,.199,.307,-.086,[.132,.513,.215],[.867,.663,.077],[-.262,.126,.179,.243,.791],[.347,.092,-.131,0,1.393])
const fallLead=stance(.918,.025,.138,.54,-.013,[.157,.478,.227],[.657,.405,-.07],back,[.344,.092,-.131,0,1.393])
const overhand=stance(.885,.117,.246,2.278,-.014,[.916,.622,.028],[.196,.488,-.185],[-.157,.166,.149,.674,1.295],lunge)
const cross=stance(.806,.147,.371,2.34,.011,[.861,.169,.126],[.271,.49,-.161],[-.132,.182,.143,.817,1.385],lunge)
const wind=stance(.855,-.074,.148,.306,.065,[.043,.276,.271],[.419,.497,-.097],plant,lunge)
const pass=stance(.841,.038,.284,1.281,.062,[.473,.261,.279],[.371,.403,-.154],[-.218,.132,.149,.399,1.01],lunge)
const recoilCross=stance(.848,.113,.299,2.131,.067,[.565,.127,.179],[.214,.474,-.17],[-.149,.162,.164,.693,1.371],lunge)
const loadLow=stance(.693,-.106,.367,.444,.099,[-.028,.086,.225],[.325,.49,-.123],plant,lunge)
const rising=stance(.922,.134,.184,2.272,-.111,[.537,.593,.138],[.189,.433,-.204],[-.145,.152,.14,.44,1.352],lunge)
const upper=stance(.992,.133,-.139,2.137,-.213,[.456,1.049,.112],[.068,.396,-.213],[-.106,.203,.132,.834,1.43],lunge)
// Slip off the line as the lead glove takes the incoming fist. Keep
// the front shoe pinned until the rear heel turns into the counter.
const guard=stance(.877,-.038,.113,.89,.157,[.174,.559,.162],[.364,.535,-.116])
const receive=stance(.893,-.062,.055,.737,.139,[.148,.548,.166],[.422,.552,-.027])
const brush=stance(.832,-.09,.079,.449,.149,[.095,.531,.193],[.39,.517,-.224])
const pocket=stance(.821,-.056,.167,.517,.116,[.101,.45,.236],[.463,.459,-.309])
const fire=stance(.869,.038,.186,1.312,.081,[.275,.462,.257],[.289,.526,-.204],[-.228,.124,.179,.267,.996],front)
const returnHit=stance(.916,.111,.192,2.264,.034,[.843,.6,.046],[.158,.535,-.167],[-.159,.177,.16,.676,1.349],front)
const pullHand=stance(.879,.05,.163,1.718,.082,[.419,.499,.229],[.246,.527,-.151],[-.21,.141,.18,.342,1.121],front)
const chamberHand=stance(.87,-.056,.103,.493,.107,[.063,.498,.282],[.432,.522,-.151],plant,lunge)
const hookLoad=stance(.839,-.102,.059,.219,.071,[-.09,.521,.419],[.366,.537,-.106],plant,lunge)
const hookArc=stance(.911,.004,.145,1.403,.039,[.423,.65,.437],[.265,.49,-.139],[-.219,.136,.163,.37,1.08],lunge)
const turned=stance(.841,.051,.292,2.466,.124,[.401,.382,-.244],[.109,.366,-.31],[-.176,.15,.15,.558,1.24],lunge)
const recoverArm=stance(.866,-.026,.09,1.67,.024,[.281,.288,.147],[.25,.41,-.216],plant,lunge)
const folded=stance(.781,-.112,.659,1.123,.248,[.352,.108,.16],[.354,.13,-.112],[-.391,.092,.211,.031,.674],[.141,.103,-.161,.167,1.226])
const recoil=stance(.916,-.016,-.074,.783,-.125,[.116,.388,.288],[.429,.404,-.193])
const hurt=stance(.869,-.081,-.416,.673,-.206,[.005,.135,.242],[.453,.226,-.27],[-.349,.092,.19,0,.17],front)
const floatPose=stance(.94,0,-.195,.752,-.152,[-.141,-.062,.285],[.51,.16,-.248],[-.11,.102,.177,.907,.855],[.151,.16,-.14,.63,1.216])
const down=stance(.95,0,-.031,.338,.047,[.029,-.126,.328],[.128,-.104,-.398],[.035,.084,.061,.89,1.078],[.108,.123,-.141,1.031,1.381])
const hop=stance(.907,0,.15,.677,.13,[.173,.698,.237],[.473,.65,-.011],[-.336,.22,.09,1.031,.794],[.342,.477,-.13,.66,1.35])
const flying=stance(.938,.057,-.567,1.071,.302,[-.477,.313,.255],[.239,.53,-.081],[-.327,.468,.197,1.202,.735],[.971,.637,-.026,-.687,1.431])
const step=stance(.805,.03,.711,.95,.114,[-.078,-.035,.266],[.64,.577,.044],[-.521,.151,.14,.83,1.34],lunge)
const scare=stance(.933,.05,.022,.44,.08,[.01,.936,.338],[.339,.95,-.309],[-.297,.206,.153,.952,1.32],[.137,.319,-.12,.51,1.43])
// Key poses. Hands are targets relative to pelvis. Feet are fixed to the ground
// through the plant, then trace an arc to the next point of support.
const squat=stance(.644,-.107,.541,.37,.179,[.182,.309,.261],[.453,.44,-.122],[-.4,.09,.18,0,.49],[.307,.091,-.181,0,1.53])
const low=stance(.422,-.1,.522,1.19,.102,[-.244,-.314,.278],[.437,.23,-.209],[-.262,.095,.148,.1,.549],[.583,.311,-.366,.34,1.419])
const cut=stance(.478,.077,-.284,1.94,.256,[-.388,-.358,.155],[.217,.139,-.319],[-.117,.093,.266,.03,.521],[.965,.169,.055,-.202,1.45])
const crouch=stance(.603,-.112,.378,-.03,.12,[-.157,.033,.228],[.374,.487,-.066],[-.341,.086,.19,.004,.23],[.379,.091,-.073,0,1.37])
const rise=stance(.98,.142,-.134,2.466,-.185,[.319,1.173,.071],[.204,.449,-.235],[-.103,.212,.155,1.1,1.421],[.232,.121,-.116,.22,1.546])
const sprint=stance(.76,.131,.819,1.311,.343,[.305,.462,.279],[.48,.429,-.128],[-.443,.246,.121,1.108,1.452],[.412,.09,-.157,0,1.55])
const tackle=stance(.813,.236,1.102,2.217,.128,[.391,.001,.205],[.574,.282,-.084],[-.378,.241,.204,1.151,1.41],[.55,.093,-.08,0,1.49])
const kneel=stance(.842,.1,.133,1.812,.211,[.317,.651,.164],[.48,.571,-.14],[-.114,.227,.091,.847,1.12],[.291,.687,-.103,1.134,1.42])
const knee=stance(1.103,.208,.205,1.486,.164,[.193,.53,.227],[.598,.436,-.151],[-.343,.452,.038,1.205,1.23],[.238,1.044,-.007,1.247,1.476])
const hammerLoad=stance(.872,.025,.063,.953,.135,[.347,.94,.156],[.517,.829,-.068],[-.391,.347,.164,1.164,1.121],[.266,.656,-.096,.947,1.421])
const hammerArc=stance(.927,.075,.304,1.367,.116,[.56,.705,.125],[.582,.682,-.02],[-.354,.41,.16,1.076,1.214],[.317,.693,-.107,.831,1.388])
const hammer=stance(.88,.153,.684,1.646,.16,[.919,.124,.11],[.881,.173,-.053],[-.285,.34,.201,1.05,1.17],[.421,.578,-.107,.712,1.341])
const pick=stance(.83,.104,.308,1.429,-.117,[.676,.606,.213],[.612,.486,-.158],back,lunge)
const load=stance(.65,.075,.65,2.644,.132,[.615,.622,.149],[.494,.438,-.259],[-.365,.093,.195,.06,1.037],[.221,.091,-.075,0,1.955])
const hoist=stance(.93,-.04,-.45,3.462,-.23,[-.326,.837,.113],[-.194,.901,-.159],[-.361,.092,.118,0,-.22],[.257,.093,-.213,0,2.717])
const sling=stance(.855,-.21,-.871,4.125,.106,[-.851,.233,.187],[-.694,.153,-.126],[-.524,.094,.123,0,-1.5],[.181,.212,-.146,.99,2.806])
const flip=stance(.95,.022,.217,.506,.251,[-.279,.401,.337],[.608,.609,-.203],[-.231,.614,.097,1.07,.61],[.27,.348,-.176,1.16,1.193])
const reel=stance(.887,-.012,.163,-.755,.066,[-.287,.269,.192],[-.003,.547,-.316],[-.553,.728,.067,.643,-.74],[.041,.092,.044,0,1.214])
const backheel=stance(.973,.02,.587,-1.982,.181,[.459,.322,.256],[.58,.069,-.274],[-.932,1.261,-.103,.116,-1.362],[.049,.092,.041,0,.138])
const fan=stance(.939,0,.061,-3.137,-.03,[.379,.354,-.367],[-.467,.188,-.354],[-.037,1.222,.902,.243,.03],[.049,.092,.041,0,-.877])
const arc=stance(.943,.059,-.551,-4.583,.048,[-.08,.329,.159],[-.676,.21,-.162],[.974,1.421,.182,-.276,1.301],[.049,.092,.041,0,-1.828])
const retract=stance(.855,.006,-.122,-5.427,.033,[.195,.271,.226],[.145,.392,-.289],[.346,.562,.131,.74,1.358],[.048,.092,.052,0,-3.14])
const strikeElbow=stance(.902,.197,.441,2.792,.147,[.461,.493,-.153],[.363,.118,-.176],[-.163,.179,.184,.891,1.457],lunge)
const chop=stance(.783,.159,.664,2.029,.189,[.946,.189,.075],[.835,.271,-.065],[-.292,.163,.189,.633,1.319],lunge)
const bigWind=stance(.956,-.127,-.214,1.338,-.161,[.108,1.005,.125],[.132,1.021,-.036])
const reelHit=stance(.876,-.117,-.23,1.469,-.158,[.247,.365,.202],[-.141,.162,-.239],[-.427,.096,.193,0,.422],[.136,.189,-.058,.649,1.451])
const flinch=stance(.892,-.044,-.298,1.324,-.287,[.243,.504,.342],[.463,.318,-.292],[-.303,.098,.179,.09,.692],[.223,.097,-.099,0,1.264])
const crush=stance(.883,-.118,.159,1.168,.181,[.251,.207,.22],[.268,.232,-.178],[-.275,.092,.087,0,.632],front)
const dip=stance(.783,-.106,.469,.146,.089,[.269,.557,.177],[.496,.582,-.142],[-.306,.105,.143,.174,.618],[.291,.15,-.285,.438,1.486])
const bank=stance(.816,.014,.286,1.283,.31,[.32,.562,.267],[.349,.424,-.174],[-.296,.181,.401,.657,.478],[.342,.097,-.133,.047,1.486])
const tuck=stance(.783,-.022,.361,.621,.162,[.222,.134,.186],[.338,.196,-.224],[-.379,.421,.18,.493,.621],[.368,.529,-.105,.461,1.428])
const hookStart=stance(.838,-.088,.107,.285,.08,[-.118,.421,.327],[.291,.64,-.069],plant,lunge)
const hook=stance(.897,.18,.224,2.035,.046,[.712,.544,.092],[.296,.539,-.121],[-.067,.184,.179,.769,1.14],lunge)
const hookThrough=stance(.903,.163,.281,2.452,.123,[.632,.563,-.273],[.285,.292,-.156],[-.052,.19,.154,.849,1.606],lunge)
const axeKnee=stance(.963,-.017,-.31,1.114,.204,[.064,.497,.211],[.312,.387,-.087],plant,[.485,1.682,-.037,-.246,1.24])
const axeTop=stance(.954,.031,-.344,1.175,.178,[.011,.341,.281],[.276,.277,-.132],plant,[.491,1.743,.043,-.117,1.502])
const axeDown=stance(.846,.082,-.117,1.479,.209,[.022,.472,.266],[.36,.382,-.184],plant,[1.016,1.041,.063,-.914,1.54])
const axeStop=stance(.797,.193,.142,1.352,.183,[.306,.458,.206],[.392,.32,-.128],plant,[.848,.257,.018,-.387,1.467])
const headKick=stance(.962,-.053,-.396,.881,.205,[-.231,.346,.26],[.133,.403,-.156],plant,[.741,1.383,.043,-.775,1.413])
const wrap=stance(.682,.118,.548,.593,.082,[.694,.28,.246],[.677,.331,-.26],[-.289,.139,.164,.419,1.133],[.419,.091,-.093,0,1.467])
const liftChest=stance(.965,.009,-.243,1.123,-.076,[.468,.73,.214],[.467,.698,-.189],[-.272,.114,.087,.061,.451],[.325,.091,-.134,0,1.389])
const slamDown=stance(.617,.164,.985,1.443,.323,[.779,-.263,.219],[.719,-.281,-.173],[-.396,.176,.103,1.087,1.321],[.476,.093,-.116,0,1.488])
// Shared contact keys hold the grip and the recipient in the same
// coordinate frame through each wind-up and change of support.
const seize=stance(.819,.046,.192,1.313,.142,[.557,.503,.207],[.602,.516,-.159],plant,lunge)
const drag=stance(.797,-.039,.182,1.177,.197,[.412,.535,.171],[.43,.507,-.113],plant,lunge)
const rear=stance(.906,-.062,-.221,1.145,-.216,[.56,.453,.173],[.592,.489,-.131],plant,lunge)
const nod=stance(.861,.091,.465,1.44,.336,[.436,.387,.164],[.49,.436,-.157],[-.166,.123,.126,.296,1.177],lunge)
const clinch=stance(.926,.05,.097,1.251,.188,[.368,.536,.167],[.396,.52,-.143],[-.169,.091,.103,0,.75],[.194,.994,-.038,1.328,1.412])
const punchLoad=stance(.807,-.044,.121,.521,.142,[.016,.233,.278],[.481,.492,-.116],plant,[.278,.168,-.104,.484,1.318])
const finish=stance(.911,.113,.172,2.035,-.067,[.812,.596,.123],[.247,.356,-.129],[-.16,.181,.145,.576,1.292],lunge)
const braceWall=stance(.802,.151,.469,1.594,.231,[.676,.473,.152],[.657,.439,-.16],[-.245,.212,.159,.702,1.155],[.499,.091,-.153,0,1.322])
const snag=stance(.868,-.038,.14,1.093,.067,[.327,.399,.266],[.241,.376,-.213],[-.286,.091,.171,.01,.489],front)
const bumped=stance(.91,-.039,-.32,1.186,-.303,[.197,.294,.321],[.21,.18,-.263],[-.247,.091,.152,.018,.745],front)
const winded=stance(.786,.007,.428,1.28,.164,[.226,.21,.299],[.348,.218,-.27],[-.271,.181,.107,.625,.84],[.193,.198,-.132,.436,1.409])
// Retime both bodies and the physical grip with a single frame map.
// The long sections are the anticipation, load and follow-through.
// Leave only a few fast frames between the wind-up and contact.
const links={
 butt:[[0,0],[9,5],[16,9],[21,10],[26,14],[33,19],[41,24],[52,33]],
 slam:[[0,0],[9,7],[14,10],[24,16],[31,17],[36,20],[41,24],[52,32],[59,37],[70,46]],
 toss:[[0,0],[10,6],[15,9],[23,15],[26,16],[31,20],[37,25],[42,29]],
 shove:[[0,0],[9,6],[18,11],[25,16],[30,20],[37,25],[46,31],[55,39]],
 clinch:[[0,0],[10,6],[15,9],[20,14],[25,17],[32,22],[36,24],[41,28],[50,34],[57,40],[66,47]]
}
export function linkTime(k,t){
 const a=links[k]
 if(!a)return t
 for(let j=1;j<a.length;j++){
  const [end,y]=a[j],[start,x]=a[j-1]
  if(t<=end)return x+(y-x)*(t-start)/(end-start)
 }
 return a.at(-1)[1]
}
export const linkLength=k=>links[k].at(-1)[0]
const backLoad=stance(.805,-.157,.113,.333,.107,[-.12,.479,.407],[.415,.592,-.123],plant,lunge)
const ribs=stance(.76,.162,.299,1.753,.035,[.705,.191,.128],[.312,.607,-.143],[-.161,.156,.095,.598,1.01],lunge)
const across=stance(.884,.018,.164,2.612,.156,[.241,.461,-.396],[.041,.368,-.277],plant,lunge)
const snapBack=stance(.943,.168,.109,1.682,-.087,[.844,.687,.122],[.183,.323,-.208],[-.15,.135,.182,.363,1.211],lunge)
const switchKnee=stance(.904,.042,-.199,1.539,.056,[.263,.574,.081],[.306,.524,-.169],[.295,.529,.069,.763,1.344],[.312,.203,-.147,.684,1.168])
const switchHigh=stance(.929,.117,-.367,2.011,.018,[.092,.477,.328],[.186,.265,-.362],[.947,1.544,.045,-.813,1.386],[.158,.177,-.205,.583,1.41])
// Keep the lead foot down through the rapid hand changes, then
// transfer weight over it for the rising strike or rear-leg finish.
const shovel=stance(.78,.113,.274,.314,.109,[.164,.581,.254],[.8,.181,-.008],plant,lunge)
const recoilLead=stance(.811,-.044,.183,.49,.11,[.064,.341,.252],[.416,.481,-.094],plant,lunge)
const shortHook=stance(.872,.141,.183,1.982,.11,[.685,.507,.112],[.223,.498,-.145],[-.131,.167,.158,.566,1.139],lunge)
const stepKnee=stance(.954,.126,.045,1.074,.159,[.324,.468,.217],[.387,.434,-.195],plant,[.325,1.091,-.041,1.036,1.453])
const foldKick=stance(.913,.008,-.228,1.105,.133,[.126,.474,.241],[.358,.394,-.129],plant,[.369,1.08,-.029,.61,1.411])
const stepBack=stance(.869,.049,.146,1.41,.16,[.216,.501,.329],[.26,.404,-.341],[-.072,.224,.198,.723,.997],[.246,.092,-.116,0,.68])
const liftEnd=t=>[[t-7,recoilLead],[t-5,wind],[t-2,pass],[t,rising],[t+4,upper],[t+8,upper],[t+15,duck],[t+22,ready]]
const kickEnd=t=>[[t-11,stepBack],[t-6,coil],[t-3,highKnee],[t,heel],[t+5,heel],[t+8,through],[t+13,pull],[t+18,setDown],[t+23,ready]]
// The height of the root follows gravity. Bring the knees up on the
// ascent and aim down at the opponent on the way out of the apex.
const airTuck=stance(.85,.016,.244,.681,.261,[.245,.63,.191],[.413,.462,-.133],[-.404,.331,.176,1.24,1.13],[.141,.73,-.064,.985,1.39])
const launchKnee=stance(.842,.166,.04,1.027,.328,[.093,.669,.253],[.629,.436,-.097],[-.375,.32,.162,1.03,1.12],[.286,1.001,-.056,1.518,1.531])
const castBack=stance(.812,-.011,.313,1.155,.205,[.079,.64,.327],[.436,.292,-.229],[-.483,.451,.121,1.246,1.153],[.258,.383,-.169,.687,1.274])
const skyFist=stance(.78,.119,.527,2.088,.258,[.802,.022,.09],[.233,.483,-.225],[-.423,.419,.207,1.381,.979],[.293,.54,-.174,.416,1.452])
const cutHook=stance(.72,.16,.747,2.273,.18,[.68,-.221,.024],[.151,.377,-.336],[-.204,.301,.291,1.262,.881],[.287,.558,-.239,.792,1.356])
const airChamber=stance(.811,.094,.123,1.759,.342,[.398,.458,.252],[.289,.383,-.199],[.094,.817,.229,1.134,1.335],[.183,.249,-.196,.786,1.417])
const airHeel=stance(.828,.135,-.334,2.029,.539,[.097,.48,.263],[-.54,.276,-.207],[.957,.562,.04,-.37,1.556],[-.328,.246,-.13,.762,.186])
const airStamp=stance(.824,.062,-.342,1.042,.561,[-.256,.327,.312],[.329,.38,-.117],[-.453,.409,.069,1.174,.76],[.873,.335,-.018,-.531,1.445])
const skyLoad=stance(.846,.013,.143,1.078,.162,[.149,.904,.179],[.276,.833,-.081],[-.419,.37,.181,1.315,1.33],[.143,.695,-.089,.981,1.482])
const spike=stance(.731,.139,.908,1.861,.114,[.774,-.204,.077],[.761,-.161,-.043],[-.431,.368,.127,1.146,1.142],[.234,.537,-.149,.787,1.43])
const slip=stance(.764,-.061,.32,.966,.125,[.121,.218,.269],[.339,.605,-.116],plant,lunge)
const ribHook=stance(.788,.159,.322,2.021,.151,[.788,.274,.129],[.291,.586,-.174],[-.162,.145,.156,.57,1.385],lunge)
// Three alternate links. A short lead hook sweeps across the jaw, the
// shovel hook climbs from a low slip, and the rear hand loops over guard.
const catchLoad=stance(.873,-.047,.145,1.342,.103,[.181,.467,.248],[.32,.393,-.309],plant,front)
const catchArc=stance(.903,.043,.096,.746,.039,[.094,.522,.251],[.542,.549,-.258],plant,front)
const catchHit=stance(.936,.081,.054,.128,-.034,[.096,.567,.262],[.686,.587,.061],[-.294,.096,.13,.027,.797],[.312,.128,-.152,.326,1.078])
const catchPass=stance(.929,.014,.038,.072,-.036,[.051,.476,.273],[.456,.513,.206],back,[.316,.124,-.16,.201,1.05])
const scoopLoad=stance(.748,-.073,.351,.519,.117,[.057,.087,.272],[.349,.612,-.075],plant,lunge)
const scoopPass=stance(.782,.034,.303,1.34,.061,[.447,.138,.335],[.252,.601,-.16],[-.203,.108,.17,.212,1.051],lunge)
const scoopHit=stance(.844,.127,.203,2.116,.067,[.709,.325,.056],[.201,.557,-.202],[-.174,.143,.149,.479,1.327],lunge)
const scoopTurn=stance(.909,.131,.114,2.305,.032,[.585,.469,-.061],[.18,.409,-.233],[-.157,.15,.151,.59,1.417],lunge)
const loopLoad=stance(.834,-.102,.173,.671,.058,[-.052,.48,.394],[.478,.502,-.096],plant,lunge)
const loopPeak=stance(.899,.005,.26,1.392,.128,[.368,.858,.304],[.375,.435,-.143],[-.223,.131,.151,.252,1.112],lunge)
const loopHit=stance(.868,.148,.391,2.215,.142,[.836,.62,.037],[.173,.368,-.251],[-.118,.187,.161,.727,1.413],lunge)
const loopPass=stance(.811,.151,.404,2.415,.148,[.654,.391,-.105],[.178,.336,-.248],[-.113,.19,.173,.772,1.412],lunge)
// Fold the striking leg first, then take the landing into the opposite
// hand. Keep both feet under the shoulders during the rise.
const kneeDrop=stance(.901,.133,.181,1.292,.137,[.231,.541,.247],[.434,.486,-.168],[-.226,.133,.161,.469,1.11],[.32,.456,-.131,.751,1.375])
const kneePlant=stance(.782,.068,.276,.951,.099,[.201,.522,.246],[.387,.391,-.129],plant,lunge)
const sinkToRise=stance(.706,-.067,.356,.472,.108,[.019,.058,.24],[.397,.443,-.085],plant,lunge)
const spring=stance(.811,.052,.27,1.336,.104,[.392,.213,.244],[.314,.474,-.147],[-.184,.133,.147,.341,1.033],lunge)
// Lift both hands together as the trailing foot leaves the floor. The
// weight falls through the wrists and is caught by the planted lead leg.
const takeoff=stance(.803,-.039,.274,.771,.097,[.253,.657,.164],[.37,.669,-.055],plant,[.28,.209,-.129,.573,1.372])
const vault=stance(1.148,.044,-.119,1.201,.269,[.136,.953,.147],[.195,.951,.037],[-.336,.418,.161,1.214,1.272],[.361,.751,-.121,.716,1.356])
const crest=stance(1.219,.078,-.16,1.314,.311,[.106,1.056,.115],[.159,1.058,.009],[-.352,.541,.177,1.349,1.391],[.388,.751,-.134,.729,1.481])
const downswing=stance(1.156,.117,.205,1.489,.221,[.649,.791,.118],[.65,.772,.015],[-.36,.422,.193,.981,1.184],[.415,.534,-.137,.326,1.522])
const smash=stance(.999,.164,.669,1.775,.168,[.833,.317,.108],[.793,.333,-.002],[-.296,.247,.205,.889,1.199],[.383,.198,-.113,.251,1.498])
const follow=stance(.701,.178,.911,1.683,.196,[.636,-.044,.102],[.606,-.018,-.005],[-.342,.15,.185,.61,1.043],lunge)
// The two feet mark the push, suspension and catch. These are local
// sole positions, so the rear leg can counterbalance the flying fist.
const springLoad=stance(.712,-.097,.345,.497,.119,[.018,.298,.271],[.43,.496,-.127],plant,lunge)
const drawIn=stance(.757,.016,.273,1.183,.128,[.399,.214,.304],[.32,.497,-.167],[-.208,.125,.142,.271,.884],lunge)
const springStep=stance(.938,.004,.231,.835,.075,[.079,.506,.327],[.526,.562,-.104],[-.271,.18,.156,.742,.996],[.31,.463,-.117,1.114,1.344])
const hang=stance(1.164,.032,.126,1.117,.097,[.181,.623,.319],[.476,.573,-.181],[-.309,.448,.167,1.12,1.043],[.359,.812,-.121,1.197,1.352])
const sail=stance(1.227,.119,.374,1.691,-.037,[.54,.454,.239],[.214,.365,-.193],[-.484,.559,.189,1.12,.796],[.307,.738,-.104,1.049,1.317])
const flyingFist=stance(1.171,.155,.433,2.268,-.107,[.872,.264,.03],[-.12,.132,-.223],[-.685,.832,.221,1.056,.811],[.128,.57,-.162,1.246,1.36])
const carryFist=stance(1.042,.206,.604,2.404,-.053,[.741,.26,-.092],[-.137,.066,-.287],[-.573,.646,.224,1.115,.815],[.334,.274,-.122,.826,1.379])
const catchFist=stance(.763,.158,.447,1.941,.046,[.561,.262,.053],[.179,.362,-.205],[-.313,.202,.162,.913,1.158],lunge)
// In the switch, the lead knee drives the jump. It folds underneath
// while the opposite heel crosses the chest line at the apex.
const bicycle=stance(1.122,-.005,-.249,1.172,.179,[.163,.534,.187],[.268,.521,-.148],[-.129,.427,.174,.812,1.24],[.388,1.005,-.126,.65,1.326])
const exchange=stance(1.26,.068,-.342,1.762,.161,[.096,.373,.274],[-.197,.449,-.236],[.278,.854,.224,.669,1.261],[.316,.824,-.132,1.027,1.11])
const airborne=stance(1.312,.087,-.49,2.097,.267,[.017,.39,.274],[-.508,.266,-.17],[.614,1.193,.198,.032,1.416],[.048,.684,-.141,1.17,.823])
const flyHeel=stance(1.273,.094,-.642,2.235,.349,[-.086,.386,.302],[-.719,.123,-.105],[.979,1.468,.046,-.603,1.546],[-.262,.667,-.168,1.28,.436])
const flyBack=stance(1.114,.084,-.489,2.41,.316,[-.103,.34,.347],[-.503,.2,-.195],[.702,1.276,-.002,-.399,1.488],[-.228,.343,-.161,.96,.449])
const catchHeel=stance(.899,.056,-.099,1.95,.093,[.241,.41,.228],[-.131,.343,-.297],[.316,.671,.171,.581,1.368],[-.047,.092,-.121,0,.903])
// A rising outside arc, a checked heel above the head, then a steep
// descent. The rear foot absorbs the landing before the lead foot plants.
const climb=stance(1.089,-.054,-.284,.947,.192,[.131,.568,.233],[.186,.408,-.169],[-.241,.297,.157,.688,.486],[.406,1.273,-.229,.079,1.391])
const peak=stance(1.181,-.052,-.486,1.039,.202,[-.134,.45,.241],[.129,.361,-.194],[-.273,.393,.112,.799,.728],[.422,1.951,-.119,-.125,1.431])
const rake=stance(1.114,.082,-.368,1.121,.123,[-.163,.353,.263],[.28,.469,-.213],[-.267,.299,.129,.837,.41],[.816,1.708,.055,-.496,1.495])
const stamp=stance(.959,.122,-.154,1.282,.076,[.053,.517,.247],[.392,.379,-.174],[-.194,.108,.123,.15,.52],[.994,1.304,.087,-.932,1.567])
const sinkHeel=stance(.719,.169,.383,1.641,.117,[.474,.414,.252],[.42,.247,-.178],plant,[.723,.117,.001,.18,1.413])
const leapEnd=[[11,drawIn],[14,springLoad],[17,springStep],[20,hang],[22,hang],[24,sail],[26,flyingFist],[30,flyingFist],[33,carryFist],[36,catchFist],[40,catchFist],[46,brace],[49,ready]]
const switchEnd=[[11,drawIn],[13,springLoad],[15,springStep],[18,bicycle],[21,exchange],[24,airborne],[26,airborne],[29,flyHeel],[33,flyHeel],[36,flyBack],[40,catchHeel],[45,setDown],[51,ready]]
const dropEnd=[[11,drawIn],[13,brace],[15,chamber],[19,climb],[23,peak],[26,peak],[29,rake],[31,stamp],[34,stamp],[38,axeStop],[41,sinkHeel],[45,sinkHeel],[53,ready]]
// A fourth tap can branch here after the first strike of a split finish,
// or before the uppercut or heel commits. Use the same contact keys.
const followUp=[[0,brace],[3,recoilLead],[7,ribs],[9,ribs]]
const longEntry=[[0,brace],[3,drawLead],[6,jab],[8,jab],[11,recoilLead],[15,ribs],[17,ribs]]
const extend=keys=>longEntry.concat(keys.map(([t,key])=>[t+8,key]))
const more={
 leapCross:extend(leapEnd),flyingHeel:extend(switchEnd),fallingHeel:extend(dropEnd),
 shortCross:followUp.concat(leapEnd),shortHeel:followUp.concat(switchEnd),shortDrop:followUp.concat(dropEnd),
 kneeRise:[[0,kneePlant],[3,recoilLead],[6,shovel],[8,shovel],[11,recoilLead],[14,sinkToRise],[16,spring],[18,rising],[21,upper],[26,upper],[33,brace],[40,ready]],
 vaultSmash:[[0,stepBack],[4,takeoff],[9,vault],[12,crest],[14,crest],[16,downswing],[18,smash],[23,smash],[27,follow],[32,follow],[38,brace],[41,ready]],
 checkHook:[[0,ready],[3,catchLoad],[5,catchArc],[7,catchHit],[10,catchHit],[13,catchPass],[17,brace],[21,ready]],
 shovel:[[0,fallLead],[4,scoopLoad],[6,scoopPass],[8,scoopHit],[11,scoopHit],[14,scoopTurn],[18,recoilCross],[25,ready]],
 overcut:[[0,fallLead],[4,loopLoad],[7,loopPeak],[10,loopHit],[14,loopHit],[17,loopPass],[22,recoilCross],[28,ready]],
 vaultKnee:[[0,hop],[2,airTuck],[5,launchKnee],[9,launchKnee],[15,airTuck],[24,hop],[34,brace]],
 jumpCross:[[0,hop],[2,castBack],[5,skyFist],[9,skyFist],[16,castBack],[25,hop],[34,brace]],
 skyHook:[[0,launchKnee],[3,castBack],[6,cutHook],[9,cutHook],[15,airChamber],[22,airTuck],[30,brace]],
 switchBoot:[[0,skyFist],[3,airTuck],[6,airStamp],[10,airStamp],[16,airTuck],[23,hop],[31,brace]],
 diveHeel:[[0,cutHook],[3,airChamber],[7,airHeel],[12,airHeel],[17,airChamber],[23,hop],[29,brace]],
 meteor:[[0,airStamp],[3,skyLoad],[4,skyLoad],[7,spike],[12,spike],[19,castBack],[24,brace]],
 liver:[[0,brace],[3,slip],[7,ribHook],[10,ribHook],[15,pivot],[23,ready]],
 highSnap:[[0,brace],[4,shove],[6,foldKick],[9,headKick],[13,headKick],[18,foldKick],[23,windBack],[29,ready]],
 corkscrew:[[0,brace],[3,recoilLead],[6,jab],[8,jab],[11,slip],[14,ribHook],[16,ribHook],...liftEnd(25)],
 switchback:[[0,brace],[3,chamber],[6,snap],[9,snap],[12,stepBack],[16,overhand],[19,overhand],...kickEnd(32)],

 split:[[0,windBack],[4,brace],[7,shovel],[10,shovel],...liftEnd(21)],
 scissor:[[0,windBack],[4,chamber],[8,snap],[11,snap],[16,switchKnee],[20,switchKnee],[24,switchHigh],[29,switchHigh],[35,switchKnee],[41,brace],[47,ready]],
 torrent:[[0,pivot],[3,brace],[6,shovel],[8,shovel],[10,recoilLead],[15,shortHook],[17,shortHook],...liftEnd(29)],
 ricochet:[[0,brace],[2,recoilLead],[7,ribs],[10,ribs],[13,brace],[16,jab],[17,jab],...kickEnd(31)],
 piston:[[0,brace],[3,chamber],[6,stepKnee],[8,stepKnee],[13,brace],[16,jab],[18,jab],[20,stance(.92,.016,.052,.901,.075,[.146,.476,.324],[.564,.623,-.207],plant,lunge)],[23,bigWind],[24,bigWind],[30,chop],[35,chop],[42,squat],[52,ready]],
 pendulum:[[0,brace],[3,chamber],[5,jabFoot],[7,snap],[10,snap],[14,foldKick],[17,headKick],[19,headKick],[24,foldKick],[28,axeTop],[31,axeTop],[34,axeDown],[38,axeStop],[41,axeStop],[49,setDown],[56,ready]],
 pistonLift:[[0,brace],[4,duck],[7,jab],[9,jab],...liftEnd(20)],
 pistonHeel:[[0,brace],[2,recoilLead],[7,ribs],[10,ribs],...kickEnd(23)],
 backhand:[[0,brace],[4,backLoad],[6,backLoad],[9,ribs],[12,ribs],[17,across],[21,across],[24,stance(.929,.099,.164,2.25,.039,[.523,.599,.015],[.141,.344,-.116],plant,lunge)],[26,snapBack],[32,snapBack],[40,brace],[47,ready]],
 wheel:[[0,brace],[5,chamber],[9,snap],[13,snap],[18,shove],[23,switchKnee],[25,switchKnee],[29,switchHigh],[35,switchHigh],[40,switchKnee],[46,brace],[53,ready]],
 butt:[[0,seize],[5,drag],[9,rear],[10,rear],[14,nod],[19,nod],[24,drag],[33,ready]],
 clinch:[[0,seize],[6,drag],[9,drag],[14,clinch],[17,clinch],[22,punchLoad],[24,punchLoad],[28,finish],[34,finish],[40,pivot],[47,ready]],
 shove:[[0,seize],[6,wrap],[11,drag],[16,seize],[20,braceWall],[25,braceWall],[31,duck],[39,ready]],
 heldButt:[[0,snag],[6,snag],[11,stance(.918,.013,.071,1.045,.052,[.29,.468,.203],[.273,.398,-.127])],[14,bumped]],
 heldKnee:[[0,snag],[9,snag],[14,winded],[18,winded],[24,folded],[28,bumped]],
 heldWall:[[0,snag],[7,snag],[13,recoil],[17,scare],[20,hurt]],
 slam:[[0,pick],[6,wrap],[10,wrap],[16,liftChest],[17,liftChest],[20,stance(.863,.069,.441,1.196,.23,[.738,.432,.153],[.731,.387,-.14],back,lunge)],[24,slamDown],[32,slamDown],[37,squat],[46,ready]],
 carry:[[0,recoil],[7,folded],[15,tuck],[19,flip],[24,down]],
 hook:[[0,duck],[5,hookStart],[7,hookStart],[10,stance(.872,.07,.217,1.188,.147,[.511,.473,.341],[.379,.568,-.119],plant,lunge)],[12,hook],[15,hook],[20,hookThrough],[27,pivot],[36,ready]],
 axe:[[0,ready],[5,chamber],[10,axeKnee],[13,axeTop],[16,axeTop],[19,axeDown],[23,axeStop],[26,axeStop],[33,setDown],[41,ready]],
 double:[[0,brace],[4,chamber],[5,jabFoot],[7,snap],[10,snap],[15,shove],[17,shove],[20,headKick],[25,headKick],[30,windBack],[37,brace],[44,ready]],
 crush:[[0,duck],[6,bigWind],[10,bigWind],[13,stance(.899,.054,.236,1.696,.126,[.651,.767,.124],[.598,.786,-.114],plant,lunge)],[16,chop],[22,chop],[30,squat],[40,ready]],
 weave:[[0,ready],[3,dip],[8,bank],[12,duck],[17,ready]],
 tumble:[[0,flinch],[5,hurt],[11,tuck],[18,floatPose],[31,down]],
 sweep:[[0,ready],[5,squat],[9,low],[13,cut],[20,cut],[26,low],[33,squat],[41,ready]],
 lift:[[0,ready],[5,crouch],[8,crouch],[11,rising],[14,rise],[20,rise],[26,upper],[32,duck],[39,ready]],
 rush:[[0,step],[4,sprint],[7,tackle],[14,tackle],[22,sprint],[30,ready]],
 knee:[[0,brace],[3,takeoff],[6,kneel],[9,knee],[15,knee],[19,kneeDrop],[22,kneePlant],[25,kneePlant],[30,brace],[34,ready]],
 hammer:[[0,hop],[3,hammerLoad],[5,hammerArc],[8,hammer],[16,hammer],[22,airTuck],[27,hop],[31,duck]],
 spin:[[0,ready],[3,duck],[7,reel],[11,backheel],[12,backheel],[16,fan],[20,arc],[25,arc],[30,retract],[38,stance(.849,0,.1,.67-TAU,.14,hand,lead,back,[.256,.092,-.149,0,1.416-TAU])],[39,ready],[46,ready]],
 grab:[[0,ready],[5,pick],[10,pick],[16,duck],[26,ready]],
 toss:[[0,pick],[6,load],[9,load],[15,hoist],[20,sling],[25,sling],[30,hoist],[39,ready]],
 caught:[[0,snag],[7,folded],[14,flip],[20,floatPose]],
 elbow:[[0,ready],[8,duck],[14,pivot],[18,strikeElbow],[26,strikeElbow],[41,ready]],
 chop:[[0,ready],[12,bigWind],[24,bigWind],[29,chop],[37,chop],[46,squat],[58,ready]],
 round:[[0,ready],[7,pivot],[13,coil],[16,coil],[18,highKnee],[20,heel],[26,heel],[29,through],[35,pull],[41,setDown],[48,ready]],
 twist:[[0,recoil],[3,reelHit],[10,reelHit],[18,duck],[26,ready]]
}

const reachDown=stance(.735,-.014,.398,1.564,.27,[.408,.139,.31],[.325,.452,-.195],plant,lunge)
const carryBack=stance(.839,-.103,-.143,.321,.041,[-.168,.483,.376],[.498,.543,-.105],plant,lunge)
const swipe=stance(.848,.145,.237,2.196,.049,[.885,.516,.129],[.351,.372,-.227],[-.188,.187,.176,.739,1.134],lunge)
// The prop tracks share a reach pose. At the grip the hand targets
// adapt to the object's actual location, then the authored arc takes over.
const gather=stance(.645,-.05,.411,1.322,.227,[.346,-.053,.247],[.386,-.042,-.188],plant,lunge)
const cradle=stance(.767,-.089,.079,1.153,.102,[.356,.286,.216],[.362,.279,-.209],plant,lunge)
const raisedSeat=stance(.945,-.091,-.271,1.289,.067,[-.115,1.087,.258],[.026,1.112,-.214],plant,[.302,.123,-.057,.181,1.337])
const seatFall=stance(.904,.093,.112,1.643,-.121,[.642,.893,.221],[.697,.897,-.192],plant,lunge)
const slamSeat=stance(.764,.204,.459,1.647,-.093,[.801,.354,.238],[.767,.329,-.15],[-.149,.16,.153,.569,1.224],[.495,.092,-.081,0,1.382])
const bent=stance(.71,.167,.526,1.812,.095,[.612,-.017,.299],[.546,-.023,-.091],plant,lunge)
const rackPull=stance(.864,-.142,-.097,.942,.097,[.211,.554,.317],[.338,.56,-.169],plant,lunge)
const rackHit=stance(.876,.19,.25,1.654,.052,[.821,.509,.261],[.766,.536,-.223],[-.167,.167,.163,.707,1.25],lunge)
const boxLoad=stance(.698,-.082,.341,.934,.179,[.292,.026,.34],[.434,.023,-.106],plant,lunge)
const liftBox=stance(.931,.117,-.052,1.512,-.104,[.751,.722,.246],[.697,.712,-.247],plant,lunge)
const mugReady=stance(.774,-.102,.111,.647,.082,[.142,.16,.271],[.439,.571,-.063],plant,lunge)
const mugHit=stance(.925,.14,.204,1.932,.015,[.837,.576,.095],[.239,.518,-.177],plant,lunge)
const cupFollow=stance(.963,.089,.004,2.132,-.17,[.392,.965,.042],[.261,.436,-.18],plant,lunge)
const highArc=stance(.929,-.085,-.173,.464,.081,[-.254,.936,.295],[.499,.464,-.086],plant,lunge)
const flowerHit=stance(.824,.157,.309,2.259,.078,[.836,.612,.146],[.264,.301,-.226],plant,lunge)
const reverse=stance(.822,-.007,.19,2.231,.147,[.369,.421,-.247],[.378,.25,-.182],plant,lunge)
const ringHit=stance(.872,.136,.202,2.146,.041,[.832,.584,.096],[.291,.387,-.171],plant,lunge)
const ringBack=stance(.936,.119,.072,1.484,-.05,[.802,.633,.277],[.414,.375,-.079],plant,lunge)
const palm=stance(.892,.105,.14,1.902,.062,[.796,.494,.117],[.31,.396,-.171],plant,lunge)
const poleWind=stance(.857,-.142,.013,.213,.171,[-.083,.432,.331],[.346,.6,.11],plant,lunge)
const poleHit=stance(.844,.16,.199,2.178,.092,[.521,.444,.166],[.801,.459,-.089],plant,lunge)
const computerWind=stance(.846,-.126,-.083,.496,.121,[-.028,.683,.436],[.339,.617,.246],plant,lunge)
const computerHit=stance(.847,.154,.237,1.941,.093,[.845,.546,.197],[.748,.549,-.191],plant,lunge)
const itemPoses={
 hinge:[[0,ready],[5,gather],[9,cradle],[12,computerWind],[14,computerWind],[17,computerHit],[21,computerHit],[26,reverse],[30,pivot],[38,ready]],
 crash:[[0,ready],[5,gather],[9,cradle],[14,raisedSeat],[16,raisedSeat],[19,seatFall],[21,slamSeat],[25,slamSeat],[30,bent],[38,brace],[46,ready]],
 press:[[0,ready],[5,gather],[9,rackPull],[12,rackPull],[16,rackHit],[21,rackHit],[25,stance(.81,.152,.32,1.69,.073,[.534,.291,.315],[.49,.32,-.218],plant,lunge)],[31,brace],[39,ready]],
 heave:[[0,ready],[5,gather],[10,boxLoad],[13,boxLoad],[16,cradle],[18,liftBox],[23,liftBox],[28,stance(.933,.053,-.21,1.544,-.103,[.263,.856,.361],[.281,.833,-.24],plant,lunge)],[34,pivot],[42,ready]],
 scoop:[[0,ready],[4,reachDown],[7,mugReady],[8,mugReady],[11,mugHit],[14,mugHit],[18,cupFollow],[22,pivot],[27,ready]],
 bouquet:[[0,ready],[4,reachDown],[10,highArc],[12,highArc],[14,stance(.909,.012,.107,1.447,-.045,[.59,.943,.325],[.417,.319,-.17],plant,lunge)],[16,flowerHit],[20,flowerHit],[25,reverse],[29,pivot],[35,ready]],
 ring:[[0,ready],[4,reachDown],[7,carryBack],[8,carryBack],[11,ringHit],[14,ringHit],[17,reverse],[18,reverse],[21,ringBack],[25,ringBack],[30,brace],[36,ready]],
 fan:[[0,ready],[4,reachDown],[7,reverse],[9,reverse],[12,palm],[16,palm],[19,stance(.891,.043,.033,.883,.081,[.362,.587,.52],[.429,.404,-.087],plant,lunge)],[24,brace],[28,ready]],
 pole:[[0,ready],[5,gather],[11,poleWind],[15,poleWind],[18,cradle],[20,poleHit],[23,poleHit],[30,reverse],[36,pivot],[43,ready]]
}

const tracks={...reactions(stance,ready),...more,...itemPoses,
 prop:[[0,ready],[4,reachDown],[8,carryBack],[10,carryBack],[12,stance(.865,.015,.057,1.221,.064,[.443,.569,.33],[.438,.489,-.145],plant,lunge)],[14,swipe],[18,swipe],[22,hookThrough],[27,pivot],[33,ready]],
 fallen:[[0,stance(.935,0,-2.449,2.81,.118,[-.304,-.455,.103],[-.234,-.361,-.194],[.747,.563,.212,.18,1.397],[.339,.496,-.168,.464,1.24])]],
 jab:[[0,ready],[2,drawLead],[5,jab],[10,jab],[14,fallLead],[18,ready]],
 cross:[[0,fallLead],[2,wind],[5,pass],[7,cross],[11,cross],[15,recoilCross],[20,brace],[24,ready]],
 upper:[[0,recoilCross],[5,loadLow],[8,loadLow],[10,stance(.796,.009,.339,1.283,.036,[.344,.163,.264],[.287,.44,-.16],plant,lunge)],[12,stance(.866,.054,.248,1.832,-.028,[.411,.376,.161],[.231,.439,-.183],[-.201,.122,.155,.226,1.175],lunge)],[13,rising],[15,rising],[18,upper],[24,upper],[29,stance(.949,.08,.048,1.715,.039,[.416,.573,.187],[.133,.181,-.261])],[35,ready]],
 snap:[[0,ready],[2,sit],[5,chamber],[6,jabFoot],[8,snap],[14,snap],[16,snapEnd],[20,chamber],[25,brace],[30,ready]],
 drive:[[0,brace],[3,chamber],[5,shove],[7,thrust],[9,drive],[15,drive],[18,stance(.951,.069,-.372,1.174,.161,[-.338,.161,.254],[.256,.443,-.131],[-.15,.093,.146,0,.177],[.965,1.258,.044,-.927,1.455])],[21,windBack],[26,brace],[34,ready]],
 heel:[[0,brace],[5,pivot],[12,coil],[13,coil],[16,highKnee],[19,heel],[26,heel],[30,through],[35,pull],[40,setDown],[48,ready]],
 strike:[[0,ready],[10,chamberHand],[15,chamberHand],[19,fire],[21,overhand],[25,overhand],[32,pullHand],[46,ready]],
 swing:[[0,ready],[12,hookLoad],[19,hookLoad],[23,hookArc],[26,overhand],[31,overhand],[37,turned],[44,recoverArm],[55,ready]],
 brushed:[[0,overhand],[5,turned],[8,turned],[15,recoverArm],[24,ready]],
 deflect:[[0,receive],[4,brush],[7,pocket],[15,guard]],
 riposte:[[0,receive],[4,brush],[6,pocket],[9,fire],[12,returnHit],[15,returnHit],[20,pullHand],[24,guard],[30,ready]],
 boot:[[0,ready],[9,sit],[15,shove],[19,shove],[21,thrust],[23,drive],[29,drive],[35,windBack],[42,brace],[51,ready]],
 leap:[[0,duck],[10,scare],[23,scare],[33,hop],[45,duck],[53,ready]],
 air:[[0,hop],[5,flying],[19,flying],[26,hop],[32,duck]],
 jump:[[0,duck],[4,squat],[9,hop],[18,airTuck],[23,airTuck],[31,hop],[39,brace],[44,duck]],
 stagger:[[0,flinch],[3,hurt],[8,hurt],[15,stance(.851,-.052,.32,.28,.136,[.163,.199,.267],[.348,.285,-.102])],[24,ready]],
 fold:[[0,crush],[5,folded],[24,folded],[36,duck],[42,ready]],
 block:[[0,ready],[3,guard]],slide:[[0,duck],[4,step],[13,step],[22,ready]],
 skid:[[0,guard],[4,stance(.813,-.117,-.24,.844,.164,[.13,.663,.12],[.28,.676,-.033])],[13,guard]],
 thrown:[[0,flinch],[4,hurt],[12,floatPose],[30,down]],floor:[[0,down]],
 getup:[[0,down],[6,stance(.734,.03,.44,.66,.24,[.462,.057,.28],[.367,.131,-.231],[-.228,.186,.193,.241,.419],[.258,.119,-.164,.02,1.154])],[13,stance(.649,.026,.662,.614,.183,[.514,-.078,.229],[.56,.087,-.139])],[19,duck],[25,ready]],
 land:[[0,duck],[3,squat],[6,duck],[11,ready]]
}
function blend(a,b,t){return a.map((v,j)=>j<5?mix(v,b[j],t):v.map((x,i)=>mix(x,b[j][i],t)))}
// Monotone cubic tangents keep velocity through passing positions while
// preserving exact silhouettes on repeated keys and on direction reversals.
function sample(k,t){
 let a=tracks[k]
 for(let i=1;i<a.length;i++){
  let [end,p]=a[i], [start,b]=a[i-1]
  if(t>end)continue
  if(b===p||t===end)return p
  let before=a[i-2]||a[i-1],after=a[i+1]||a[i],dt=end-start
  let u=clamp((t-start)/dt),r=u*u*(3-2*u),r0=u*(1-u)*(1-u),r1=u*u*(u-1)
  const tan=(a,b)=>a*b>0?2*a*b/(a+b):0
  function cubic(prev,x,y,next){
   const h=y-x
   if(!h)return x
   return x+r*h+r0*tan((x-prev)*dt/Math.max(1,start-before[0]),h)+r1*tan(h,(next-y)*dt/Math.max(1,after[0]-end))
  }
  const result=b.map((x,j)=>j<5?cubic(before[1][j],x,p[j],after[1][j]):x.map((v,l)=>cubic(before[1][j][l],v,p[j][l],after[1][j][l])))
  if(k==='spin'&&t>12&&t<20){
   const angle=(t-12)*PI/8
   result[7][0]=-.953*Math.cos(angle)+.02
   result[7][2]=.896*Math.sin(angle)-.103+.285*(t-12)/8
  }
  return result
 }
 return a[a.length-1][1]
}
function guardPose(f){
 const t=f.life*(f.style==='quick'?.155:f.style==='power'?.089:.124)+f.seed,b=Math.sin(t),r=Math.sin(t*.51)
 if(!f.player&&f.cool>20){
  const wear=f.rig?.outfit
  if(wear?.casual){
   const adjust=smooth(.5+.5*Math.sin(t*.68))
   const hand=wear.has('audio')?[.031+.046*b,.444+.315*adjust,.254-.092*adjust]:[.221,.371+.071*b,.102]
   return stance(.935+.013*r,.018*b,.109+.036*r,.852+.114*r,.137-.081*adjust,hand,[.31+.035*r,.266+.044*b,.021],back,front)
  }
  if(wear?.has('comms'))return stance(.936+.011*r,-.023,.067,.902,.057+.051*r,[.049,.743,.192],[.299,.145,-.093],back,front)
  if(wear?.has('double')&&f.name==='orange')return stance(.935+.011*b,-.024,.049+.014*r,.784,.063+.023*r,[.191,.433+.031*b,.199],[.299,.364+.029*r,.013],[-.244,.093,.147,0,.64],front)
  if(f.name==='boss')return stance(.956+.009*r,0,-.064,.753,.074+.031*b,[.207,.324,-.163],[.192,.21,.181],[-.233,.09,.146,.02,.453],[.218,.091,-.133,0,1.239])
  if(f.style==='technical')return stance(.96+.009*r,-.033,.04,.447,.078+.03*b,[.189,.282,.022],[.303,.275,.081+.046*r],[-.172,.092,.102,0,.533],[.186,.092,-.184,0,1.341])
  if(f.style==='power'&&f.name!=='blue')return stance(.939+.012*r,.023*r,.086,.979,.154+.019*b,[.237,.423,.144],[.277,.398,.008+.048*r],back,front)
 }
 if(f.finished){
  const w=.5-.5*Math.cos(clamp((f.life-f.endTime)/66)*TAU)
  return stance(.963+.01*b,.015*r,.015,.906,.03+.12*w,[-.044+.19*w,-.058+.847*w,.298-.199*w],[.251+.033*b,-.047,-.162],[-.226,.093,.182,0,.51],front)
 }
 if(!f.player&&f.cool>20)return stance(.976+.009*r,.016*r,-.032,.828,.035,[-.047+.031*b,-.139,.331],[.285,-.076,-.157],[-.171,.092,.147,0,.65],[.171,.092,-.155,0,1.147])
 // Different centres of gravity and lead hands keep the line-up
 // readable at the scale of a fight without changing attack windows.
 if(f.name==='orange')return stance(.884+.018*b,-.017+.035*r,.186+.035*r,.69+.078*b,.101-.026*b,
  [.263+.03*b,.562+.034*r,.155],[.544+.027*r,.346+.047*b,-.104],[-.313,.103+.01*b,.168,.128,.64],front)
 if(['blue','burgundy','graphite','boss'].includes(f.name))return stance(.86+.014*b,-.022+.032*r,.149+.022*r,1.064-.063*b,.089+.02*r,
  [.319,.37+.024*b,.188],[.411,.572-.024*b,-.147],[-.314,.092,.226,0,.585],[.319,.092,-.13,0,1.483])
 if(['green','mint','coral'].includes(f.name))return stance(.917+.019*b,.032*r,.073+.029*r,.574+.105*r,.079,
  [.128,.416+.022*r,.247],[.587+.04*b,.599+.021*r,-.117],[-.307,.101+.009*b,.215,.08,.581],front)
 if(f.style==='power')return stance(.861+.015*b,-.021+.017*r,.179+.031*r,1.094-.091*b,.145,[.316,.578+.038*b,.22],[.414,.641-.042*b,-.132],[-.278,.092,.217,0,.531],[.326,.092,-.122,0,1.5])
 if(f.style==='quick')return stance(.909+.033*b,-.04+.045*r,.018-.043*b,.373+.086*r,.053,[.174,.617+.031*b,.182],[.589-.036*r,.416+.045*r,-.084],[-.298,.116+.025*b,.158,.216+b*.21,.681],[.325,.092,-.08,0,1.442])
 if(f.style==='technical')return stance(.935+.014*r,0,.043+.017*b,.5+.062*b,.066,[.231,.224+.031*b,.274],[.539+.037*r,.554+.031*b,-.059],back,[.301,.092,-.179,0,1.27])
 if(f.player){
  // The first few beats after a strike keep the weight forward. The
  // lead arm then falls, and the chest opens over the planted back leg.
  const readyForNext=1-smooth((f.life-(f.lastBlow??-90)-29)/25)
  const weight=.021*r+.044*readyForNext
  return stance(.944+.009*b-.033*readyForNext,weight-.021,.04+.059*readyForNext+.011*r,.922+.064*r-.249*readyForNext,.028-.018*b,
   [.14+.021*b+.07*readyForNext,.284+.021*r+.271*readyForNext,.274-.075*readyForNext],[.453+.027*r+.065*readyForNext,.441+.026*b+.18*readyForNext,-.101],
   [-.25,.092,.174,0,.687],[.29,.092,-.136,0,1.375])
 }
 return stance(.893+.014*b,.033*r-.009,.117+.022*r,.638+.074*r,.095-.025*b,[.207+.019*b,.617-.013*r,.16],[.471-.032*r,.557+.034*b,-.071],[-.289,.102+.009*b,.177,.076+.069*b,.52],front)
}
function gait(f){
 const t=f.stride%1,pace=f.speed,r=f.runWeight||0
 const length=(f.cycle||1.41)/f.rig.size,plantTime=mix(.56,.371,r)
 // Turn into the aisle. Leave a little of the upper body facing the fight.
 const heading=Math.atan2(f.walkZ,Math.max(.08,f.walkX))*.69
 const side=Math.sin(heading),fw=Math.cos(heading)
 function shoe(phase,i){
  const u=phase%1,v=clamp((u-plantTime)/(1-plantTime))
  // During support, subtract every centimetre travelled from the ankle.
  // Roll off the toe, fold the trailing knee, then settle heel first.
  const rise=smooth((u-plantTime+.106)/.106)*(1-smooth((v-.11)/.53))
  const swing=Math.sin(v*PI)
  const pitch=.308*rise+(.31+.89*r)*swing*(1-v)-.19*smooth((v-.58)/.39)-.19*(1-smooth(u/.087))
  const advance=length*(plantTime*.5-u+smooth(v))-.064*rise*r
  const h=.092+swing*swing*(.061+.129*r)+.057*rise+.048*Math.max(0,-pitch)
  return [advance*f.walkX+i*(.013+.103*side),h,advance*f.walkZ-.103*fw*i,pitch,1.472-heading+.094*i]
 }
 const swing=Math.cos((t-.031)*TAU)
 const drop=Math.cos((t-.049)*TAU*2)
 const lean=(.047+.163*r)*f.walkX,twist=1.34-heading*.87-(.215+.068*r)*swing
 const arm=(i)=>{
  const forward=i*swing,reach=Math.max(0,forward)
  const x=.071+.184*r+(.268+.076*r)*forward
  const width=i*(.26+.011*Math.sin(t*TAU))
  return [fw*x+side*width,-.108+.25*r+(.153+.11*r)*reach+.049*forward**2,side*x-fw*width]
 }
 const p=stance(.953-.024*r-(.022+.022*r)*drop,.008,lean,twist,.017+lean*.23,arm(-1),arm(1),shoe(t,-1),shoe(t+.5,1))
 const q=blend(guardPose(f),p,clamp(pace))
 const curve=pace*(1-pace)*4
 // When stopping from a backswing, carry the wrist under the
 // shoulder before it comes back up into guard. A direct blend
 // passes through the elbow hinge as the chest turns.
 for(const side of [-1,1]){
  const wrist=q[side<0?5:6]
  const arc=curve*clamp(-side*swing)
  wrist[0]+=.09*arc
  wrist[1]-=.226*arc
  wrist[2]-=side*.061*curve
 }
 return q
}
const fluid=new Set(['riposte','brushed','deflect','strike','swing','block','leapCross','flyingHeel','fallingHeel','shortCross','shortHeel','shortDrop','hammer','knee','kneeRise','vaultSmash','jab','cross','liver','hook','crush','backhand','torrent','piston','checkHook','shovel','overcut'])
// The camera, input, collisions, and IK advance at 60 Hz. The render rig
// exposes selected poses on twos, threes and fours. Restart at every authored
// key, including quick reversals, instead of rounding the global game clock.
export function exposure(f){
 const {action:k,time:t}=f
 if(f.handCue||f.turnPose||f.prop||k==='floor')return t
 if(k==='caught')return Math.floor(linkTime(f.carry,Math.max(0,t-1)))
 if(links[k])return Math.floor(linkTime(k,t))
 if(f.reaction){
  const age=f.life-f.impactAt
  return age<=3?age:age<=10?2*Math.floor(age/2):9+3*Math.floor((age-9)/3)
 }
 if(k==='idle'){
  // Every moving tick needs its own pose, even for a slow thumb drag.
  if(f.speed>.01||t<f.transition||t<4)return -1-t
  return 4+5*Math.floor((t-4)/5)
 }
 const keys=tracks[k]
 if(!keys)return t
 for(let j=1;j<keys.length;j++){
  const [a,first]=keys[j-1],[b,last]=keys[j]
  if(t>=b)continue
  if(first===last)return a
  if(fluid.has(k))return t
  const span=b-a,frames=Math.max(1,Math.round(span/(span>=8?3.5:2)))
  return a+Math.floor((t-a)*frames/span)*span/frames
 }
 return keys.at(-1)[0]
}
function current(f){
 if(f.action==='caught')return sample(({slam:'carry',butt:'heldButt',clinch:'heldKnee',shove:'heldWall'})[f.carry]||'caught',linkTime(f.carry,Math.max(0,f.time-1)))
 if(f.action==='thrown'&&f.acrobat)return sample('tumble',f.time)
 if(f.action==='weave'&&f.stepDir>0){
  let p=sample('weave',f.time)
  const r=Math.sin(PI*clamp(f.time/17))
  return [p[0],p[1],p[2],p[3]+r*.61,p[4],p[5],p[6],[p[7][0],p[7][1],p[7][2]-.226*r,...p[7].slice(3)],[p[8][0],p[8][1],p[8][2]-.126*r,...p[8].slice(3)]]
 }
 if(f.action==='prop'&&f.tool.path!=='swipe')return sample(f.tool.path,f.time)
 if(tracks[f.action])return sample(f.action,linkTime(f.action,f.time))
 if(f.speed>.012)return gait(f)
 if(!f.player&&f.cool<=20&&f.cool>11)return blend(guardPose({...f,cool:21}),guardPose(f),smooth((20-f.cool)/9))
 return guardPose(f)
}

export function pose(f){
 const p=current(f)
 if(f.reaction)return react(f,p,sample,blend)
 if(f.previousPose&&f.time<f.transition)return blend(f.previousPose,p,smooth((f.time+.32)/f.transition))
 return p
}

// Turning changes the simulation direction immediately. Exchange the two
// physical sides in the old pose and let the upper body lead the new lead foot.
function turnPose(p){
 const limb=a=>[-a[0],a[1],a[2]]
 const step=a=>[...limb(a),a[3],-a[4]]
 return [p[0],-p[1],-p[2],-p[3]+.337,p[4],limb(p[6]),limb(p[5]),step(p[8]),step(p[7])]
}
export function settle(f){
 let p=pose(f)
 const old=f.displayPose
 if(old&&f.facingWas!==f.face&&Math.abs(f.roll)<.18&&!f.flight){
  f.turnPose=turnPose(old)
  if(f.action==='land'){f.previousPose=null;p=pose(f)}
  f.turnPose[3]+=TAU*Math.round((p[3]-f.turnPose[3])/TAU)
  f.rotFrames=f.action==='idle'?9:f.action==='land'?8:4
  f.rotT=0
 }
 if(f.turnPose){
  let u=++f.rotT/f.rotFrames
  if(f.action!=='idle')u=Math.max(u,f.rotT/(f.action==='land'?8:4))
  if(u>=1||Math.abs(f.roll)>.18)f.turnPose=null
  else{
   p=blend(f.turnPose,p,smooth(u))
   const turn=Math.sin(PI*u)
   p[0]-=.044*turn
   const passing=turn*(f.action==='land'?.17:1)
   // Each fist travels around its shoulder as the chest opens. A straight
   // line between mirrored endpoints would cut through the shoulder socket.
   p[5][1]-=.205*passing
   p[6][1]-=.22*passing
   p[5][2]+=.267*passing
   p[6][2]-=.237*passing
   p[7][1]+=.083*turn
   p[7][2]+=.167*turn
   p[8][2]-=.147*turn
  }
 }
 if(f.action==='block'&&f.guardTravel){
  const phase=f.guardTravel*8.2
  p=blend(p,p,0)
  p[0]-=.042+.023*Math.sin(phase)**2
  for(let i of [-1,1]){
   const shoe=p[i>0?8:7]
   shoe[1]+=.067*Math.max(0,Math.sin(phase)*i)
   shoe[2]+=.117*Math.cos(phase)*i
  }
 }
 if(f.prop&&f.action==='prop'&&f.time<=9){
  const u=smooth(f.time/4)*(1-smooth((f.time-4)/5))
  const q=f.propFrom,x=clamp((q.x-f.x)*f.face,-.32,.638),z=clamp(q.z-f.z,-.544,.467)
  const rel=clamp(q.y-ground(f.x),.09,1.347),floorPick=rel<.536
  const h=clamp(.426+rel*.388,.532,.921),dy=clamp(rel-h-.038,-.348,.437)
  const behind=clamp(-x*3.13)
  p=blend(p,stance(h,-.132*behind,(floorPick?.621:.325)*(1-behind)-.144*behind,1.394-z*.79-behind*1.323,.238,
   [x,dy,z+(f.tool.two?.17:0)],f.tool.two?[x+.042,dy,z-.175]:[.352,.468,-.109],plant,lunge),u)
 }
 if(f.slope&&f.action===f.slope.action){
  const {dy,hit}=f.slope,dt=f.time-hit
  let k=dy*smooth((dt+6)/6)*(1-smooth((dt-5)/9))
  p=blend(p,p,0)
  if(f.beat&&['leapCross','flyingHeel','fallingHeel','shortCross','shortHeel','shortDrop'].includes(f.action)){
   const part=f.beat.part,limb=part==='rear'?7:part==='drop'?8:part==='lead'?6:5
   const offset=f.time-f.beat.data[0]
   p[limb][1]+=dy*.82*smooth((offset+5)/5)*(1-smooth((offset-4)/6))
  }else if(f.action==='knee'){
   p[0]+=k*.45
   p[8][1]+=k*.8
   p[7][1]+=k*.28
  }else if(f.action==='kneeRise'||f.action==='vaultSmash'){
   const lift=f.action==='kneeRise'&&f.time>10
   const amount=dy*smooth((f.time-(lift?11:f.action==='vaultSmash'?12:0))/6)
   p[lift?5:6][1]+=amount*.74
   if(f.action==='vaultSmash')p[5][1]+=amount*.74
  }else if(['snap','boot','drive','heel','round','double'].includes(f.action)){
   const foot=p[['heel','round'].includes(f.action)?7:8]
   foot[1]+=k*.86
   p[2]-=.157*k
  }else if(['cross','jab','shovel','checkHook','overcut','upper','strike','swing','prop','hook'].includes(f.action)){
   p[f.action==='jab'||f.action==='checkHook'?6:5][1]+=k*.828
   p[2]-=k*.214
  }
 }
 // Limit residual velocity jumps where two different tracks meet.
 // Never filter through the authored contact or repeated holds.
 if(old&&!f.turnPose&&f.face===f.facingWas&&f.transition>0&&f.time<f.transition&&f.action!=='thrown'){
  p=blend(p,p,0)
  for(const j of [5,6,7,8]){
   const r=Math.hypot(...p[j].slice(0,3).map((v,k)=>v-old[j][k]))
   const max=j<7?.242:.216
   if(r>max)for(let k=0;k<3;k++)p[j][k]=mix(old[j][k],p[j][k],max/r)
  }
 }
 f.displayPose=p
 f.facingWas=f.face
 f.rig.prepare(f)
}
