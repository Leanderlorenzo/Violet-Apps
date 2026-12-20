// The same dry point traces the figure at cover scale and the town at
// street scale. Cache pen paths, including the little overdraws at joins.
export function dryPoint(step=4,spread=1){
 const marks=new Map()
 return function nib(d){
  if(marks.has(d))return marks.get(d)
  const p=new Path2D()
  let seed=5
  const pressure=()=>((seed=Math.imul(seed,16807)>>>0)/4294967296-.5)*2*spread
  const guide=document.createElementNS('http://www.w3.org/2000/svg','path')
  for(const section of d.split('M').slice(1)){
   guide.setAttribute('d','M'+section)
   const length=guide.getTotalLength(),steps=Math.ceil(length/step)
   if(!length)return new Path2D(d)
   const start=guide.getPointAtLength(0)
   p.moveTo(start.x,start.y)
   for(let i=1;i<=steps;i++){
    const point=guide.getPointAtLength(i*length/steps)
    p.lineTo(point.x+pressure(),point.y+pressure())
   }
  }
  marks.set(d,p)
  return p
 }
}

// Separate strokes keep the pen lifts on the turn.
export function roadKid({cut,pen,oval,at,pop,plate},ink,paper,red){
 // On the title, retain the slight unevenness of a single pen stroke.
 // Sample the open curves once, with ink spread tied to the path itself.
 // At playing size use the same original curves with a broader nib.
 const nib=dryPoint(),pocket=dryPoint(8.2,3.15)
 let big=false
 const line=(d,w=4)=>pen(big?nib(d):pocket(d),ink,big?w:Math.max(7.9,w*2.91))
 function shape(d,w=5,col=paper){
  cut(d,col,0)
  if(w)line(d,w)
 }
 function pom(){
  shape('M865 105L834 86L860 80L847 53L885 63L903 43L916 66Q961 42 941 72L969 77L944 97L961 118L924 111L910 129L879 111L849 125Z',5)
  if(big)line('M861 71L879 85M929 72L919 84M847 93L858 100M924 105L933 112',3.1)
 }
 function hat(santa,loose=false){
  if(santa){
   shape('M630 177Q707 26 997 54Q1128 60 1123 214Q1096 140 1002 140L1050 233Q828 135 630 177',5,red)
   shape('M632 141Q770 65 1041 195Q1081 215 1056 260Q804 139 632 181Q609 166 632 141')
   shape('M1129 182C1191 190 1152 262 1115 242Q1074 233 1096 205Q1102 181 1131 182')
   return
  }
  if(loose)shape('M629 178C692 47 1021 40 1087 280Q870 199 629 178')
  line('M648 182Q615 175 642 145C709 75 799 67 894 102M945 121C1008 144 1042 173 1068 236',4.5)
  line('M645 161C681 120 932 143 1035 208L1056 230M636 183Q640 146 715 114M640 162C725 128 994 222 1090 276Q1137 296 1118 303',4.4)
  if(big)line('M708 142Q814 132 924 168M942 120C1001 136 1044 183 1051 209M665 156L696 137',2.7)
  shape('M958 163Q1010 163 1056 227L1100 311L1038 334L1008 226L949 188Z',5)
  line('M1025 276L1081 269M1029 292L1087 286M1037 321L1094 306',5)
  if(big)line('M1018 206L1038 232M1058 328L1063 344M1070 324L1074 338M1084 320L1089 331',3)
  pom()
 }
 function uniformHat(partner){
  // The brim grazes the same crooked brow as the knitted hat. It is
  // deliberately wider on the side that droops over the officer's ear.
  at(850,140,partner?-.103:.057)
  at(-850,-140,0)
  shape('M645 133C562 74 632 67 684 39Q798-9 872 19C996 72 1096 88 1066 135L1025 191Q850 135 645 133',6)
  line('M625 100Q581 87 698 42M863 20Q902 23 962 62M1056 111L1020 175',4)
  shape('M633 118Q757 75 1042 146L1032 198Q851 124 641 165Z',4,ink)
  shape('M645 150Q567 154 543 189Q602 222 746 169Q812 145 1021 193C947 142 704 121 645 150',5)
  line('M547 187Q588 213 696 177M874 146L984 178M1012 190L1051 204',4)
  shape('M732 51Q755 62 775 43L809 62Q816 123 766 141Q723 114 732 51',5)
  line('M754 79L790 104M786 77L757 104',5)
  pop();pop()
 }
 function uniform(){
  line('M651 458L686 541L750 489L808 542L846 481M644 472L684 543',5)
  shape('M721 508L748 491L773 512L760 536L783 593L744 626L713 598L735 535Z',4,ink)
  shape('M878 509Q907 517 918 497L952 511Q957 566 915 585Q874 567 878 510',5)
  line('M897 537L930 542M916 526L913 558M913 587L942 570',4)
  line('M543 631Q696 691 1006 622M554 652Q816 724 994 644',6)
  shape('M696 646L771 651L766 695L691 689Z',6)
  line('M727 670L753 672',6)
 }
 function face(t,dazed,blink,look,santa,duty){
  // White paper blocks the scene behind the broken line at the temple.
  cut('M626 218C638 82 811 49 947 120C1159 205 1124 466 891 474Q570 437 626 218',paper,0)
  line('M707 113C615 142 595 328 661 394C708 448 811 470 875 473Q966 473 997 443',5.6)
  line('M985 438C1049 405 1116 352 1080 258Q1067 217 1026 170',5)
  if(big){
   line('M628 205C603 305 643 394 710 421Q770 455 833 460M1055 391Q1107 341 1082 266',3.1)
   line('M721 409Q805 461 908 436M763 392Q792 419 847 412',4)
  }
  if(!big)line('M630 213Q610 356 692 406M724 403Q808 466 919 441M770 395Q784 416 849 413M1053 388L1070 360',2.9)
  if(duty)uniformHat(duty.partner%2)
  else hat(santa)
  if(dazed){
   line('M746 176L799 244M797 179L738 234M846 204L893 276M902 210L842 267',6)
   oval(813,357,24,34,ink)
   return
  }
  if(blink){
   line('M742 164Q760 190 828 226L903 194M722 235L797 225M841 237L903 259',6)
  }else{
   line('M766 164C699 192 690 243 728 253Q783 273 820 239M819 230Q849 198 893 197Q947 245 881 294Q819 316 818 220',4.9)
   line('M732 136Q734 157 830 231M819 225C855 212 876 196 919 191M892 193L916 229M710 244L775 264M811 271Q865 279 909 291',4.6)
   line('M751 160L826 222M717 249Q790 277 818 234M860 296L888 291',2.5)
   at(look,0,0)
   shape('M753 226Q767 236 757 243Q735 248 753 226',2,ink)
   line('M846 242Q826 255 843 260L849 253',7)
   pop()
  }
  if(!big&&(!duty||!(duty.partner%2))){
   // At thumb size the full set of teeth closes into a black blob.
   line('M758 324Q803 329 896 362M769 331L775 382Q843 395 894 355M807 341L801 380M856 358L847 382',3.6)
   return
  }
  if(duty&&duty.partner%2){
   line('M750 352Q795 310 881 362Q862 350 838 353M771 370Q802 362 832 384',6)
   return
  }
  at(824,355,0,1,1+.042*Math.sin(t*3.4))
  line('M-52-27Q-31-30 54 10M-44-19L-37 21Q29 28 55 2M-45 9L-35 22M-46-6L32 15M-12-23L-17-4M16-5L13 20',5)
  shape('M-11-14L10-6L7 9L-16 2Z',2,ink)
  if(big)line('M-38 16L7 23L27 19M-18-22L53 11',2)
  pop()
 }
 function turned(back,santa){
  // Side view follows the left-hand figure in the drawing.
  shape('M637 210Q675 125 799 113Q925 117 1040 196C1103 233 1081 404 996 459Q942 491 787 467C659 432 569 328 637 210')
  line('M620 204Q615 233 730 215Q968 205 1072 180',5)
  line(back?'M637 348Q624 340 714 324L1084 251':'M637 348Q624 340 714 324L957 271',5)
  if(santa){
   shape('M619 206C678 101 727 10 523 171Q607 78 748 62Q931 48 1067 177Q729 230 619 206',5,red)
   shape('M517 158Q572 122 575 191Q558 224 505 205Q490 184 517 158')
  }else{
   shape('M715 195L689 356L614 346L640 201Q668 190 715 195',5)
   line('M622 292L696 303M620 310L692 324M615 332L687 343',5.5)
   at(-140,26,0);pom();pop()
  }
  if(!back){
   line('M1056 208Q953 230 962 306Q972 339 1080 301M927 222L1087 231M1084 378Q903 454 1079 405',4.2)
   oval(1044,267,13,13,ink)
  }else line('M689 415Q782 488 929 474M611 307L615 256',5)
 }
 // The title keeps its full size curves. At walking size cache only
 // rigid parts at 4.8 samples per screen unit before the joint transforms.
 function part(key,x,y,w,h,draw){
  if(big||!plate)draw()
  else plate('figure'+key,x,y,w,h,draw,.312)
 }
 function pose(t,santa,reduced,lift,phase,view,idle=0,dazed=false,cover=false,duty=null){
  big=cover
  const coat=duty?(red===ink?paper:'#405477'):santa&&red!==ink?red:paper
  if(!reduced&&idle>1.5&&view==='back')view=idle>1.69?'front':'right'
  const side=view==='left'||view==='right',back=view==='back'
  const breath=Math.sin(t*2.6),step=Math.sin(phase*Math.PI*2)
  const glance=(t%5.5>3.29&&t%5.5<4.55)?21:0
  const blink=!reduced&&t%4.75>4.62
  const scale=big ? .333 : .065
  // The patrol already has a world-space jump. Only articulate the
  // heels, shoulders and face here, with a planted pivot on each step.
  at(0,duty?0:-lift*21,step*(duty?.094:.057),scale*(view==='left'?-.82:side?.82:1),scale)
  at(-850,-800,0)
  // Shoes traced independently so they can drag behind on landing.
  part('pants',530,600,696,220,()=>{
   shape('M564 659L628 784L1174 773L1181 634Z',4)
  })
  at(698,781-(duty?Math.max(0,step)*54:0),lift*.23+(duty?step*.24:0))
  part('heel',-156,-62,310,120,()=>{
   shape('M127-9Q-132-28-111-8C-95 29 52 27 128-6')
   line('M-64 4L-102-40M-124-14Q-99-22-14-15',4)
  })
  pop()
  at(965+step*42,775-lift*36-(duty?Math.max(0,-step)*47:0),-.18*lift+(duty?step*.23:0))
  part('toe',-265,-65,540,135,()=>{
   shape('M-130-7C-260 34-81 25 11 1L211 3Q239-10 191-8C52-13-83-23-130-7')
   line('M-119-28Q-161 0-211 13M-150 6Q-11-3 64 4',4)
  })
  pop()
  at(850,692,step*.052)
  at(-850,-692+breath*5,0)
  at(601,436,lift*.71)
  part('mitt'+coat,-151,-169,307,353,()=>{
   shape('M-80 69C-149 128-112 175-49 144L-18 83')
   shape('M121-137Q-32-162-109 13C-135 76-103 105-65 71L52-10',5.6,coat)
  })
  pop()
  part('coat'+coat+santa+back,473,245,812,524,()=>{
   shape('M612 419C554 422 511 566 526 619Q545 695 657 697C808 744 931 730 991 674Q1079 676 1173 663Q1285 640 1161 470L978 294L713 296',5.4,coat)
   if(santa&&!duty){
    shape('M526 608Q689 667 1028 611L1037 640Q748 695 530 639Z',4,ink)
    if(!back)shape('M694 627L769 628L767 683L695 680Z',5)
    shape('M542 653Q641 703 782 692Q887 693 986 654L996 680Q738 780 553 680Z',4)
   }
   line('M575 669Q643 714 744 708M577 451Q501 535 531 613M987 667Q1006 678 1066 671',4)
  })
  at(1058,434,-.55*lift)
  part('sleeve'+coat,-105,-142,329,374,()=>{
   shape('M-9 107C-90 226 222 240 144 96L105 45',5)
   shape('M-40 146C30 134 155 62 174 80L166 1C183-103 102-103 19-78L-11-22Q-109 117-40 146',0,coat)
   line('M17-79C127-114 172-96 168-33L176 81Q126 70-39 146M-33 32Q-99 137-14 142Q139 77 171 81',6.1)
   line('M-42 140Q19 128 92 91M-12 173Q2 206 88 203',3.6)
  })
  pop()
  part(duty?'uniform':'buttons'+back,499,435,589,307,()=>{
   if(duty)uniform()
   else if(!back){
    line('M725 509L720 519M701 606L704 605M704 646L702 660',big?9:6)
   }else line('M677 476Q816 539 1038 472M848 553L844 676')
  })
  at(849,420,breath*.014+step*.056)
  at(-849,-420+breath*3-lift*15,0)
  part(back?'back'+santa:side?'profile'+santa:'head'+(duty?'badge'+duty.partner%2:santa)+(dazed?'x':blink?'blink':glance),464,-64,784,576,()=>{
   if(side||back)turned(back,santa)
   else face(t,dazed,blink,glance,santa,duty)
  })
  pop();pop() // head
  pop();pop() // coat
  pop();pop() // page and pose
  big=false
 }
 function flat(dir,age,santa,advance=2){
  const clamp=x=>Math.min(1,Math.max(0,x))
  // A recoil on the bumper, a squeeze under each axle, then the little
  // accordion rebound as the back wheel releases the coat.
  const r=clamp((age-.04)/.138)
  const between=clamp((advance+.39)/.89)
  const release=clamp((advance-.55)/.6)
  const squeeze=r*(.87-.25*Math.sin(Math.PI*between)-.13*release-.1*Math.sin(Math.PI*release))
  const drag=clamp((advance+.9)/1.55)
  at(dir*(3*r+3*drag),0,.173+dir*.2*Math.sin(Math.PI*r),dir*(1+.42*squeeze),1-squeeze)
  pose(0,santa,true,0,0,'front',0,true)
  pop()
  if(age<.19)return
  at((3+3*drag)*dir,0,.173)
  pen('M-22-7L-21 0M-17-9L-15 0M-12-9L-10 0M-8-9L-6 0M5-8L7 2M11-9L12 1M17-9L20 0M22-10L25 0',ink,1.35)
  pop()
 }
 function cap(santa){
  at(-50,-16,0,.058)
  hat(santa,true)
  pop()
 }
 return {pose,flat,cap}
}
