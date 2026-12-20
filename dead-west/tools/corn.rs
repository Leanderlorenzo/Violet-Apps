// Drawing and simulation share these rows, including gaps and grave clearings.
type Rows=[[f32;3];10];
fn field_rows(i:i32,j:i32)->Rows {
    let mut rows=[[0.;3];10];
    let mut h=((i+3122)*8275+(j+101)*3105) as u32;
    let mut draw=||{h=h.wrapping_mul(1664525).wrapping_add(1013904223);(h as f64/4294967296.) as f32};
    let shape=((draw()*5.) as usize).min(4);
    let dir=if draw()<0.5{-1.}else{1.};
    let i=i as f32;let j=j as f32;
    let bx=i*536.+123.+(j*2.2+i*1.7).sin()*77.;
    let by=j*284.-210.+(j*4.+i).cos()*25.;
    let n=[8,5,10,7,6][shape];let gap=[23.,29.,20.,28.,26.][shape];
    let tilt=(draw()-0.5)*12.;let split=2+(draw()*3.) as usize;
    for (k,row) in rows.iter_mut().enumerate().take(n){
        if shape==3&&k==split{continue}
        let u=k as f32/(n-1) as f32;
        let x=bx+tilt*(u-0.5)*n as f32+dir*match shape{
            0=>u*63.,1=>(u*3.7).sin()*41.,2=>u*u*81.,3 if k>=split=>64.,_=>0.
        };
        let y=by+k as f32*gap+(k as f32*41.+j).sin()*4.;
        if GRAVES.iter().any(|(a,_,_)|(a.0-x-53.).abs()<106.&&(a.1-y).abs()<79.){continue}
        if ((y+129.).abs()<62.&&x<103.&&x+120.>7.)||((y-285.).abs()<52.&&x<301.&&x+120.>227.){continue}
        *row=[x,y,match shape{4=>0.63+0.32*u,2=>0.96-0.33*u,1=>1.19,_=>0.92+0.1*(u*6.).cos()}];
    }
    rows
}
thread_local!{static FIELD:RefCell<Rows>=const{RefCell::new([[0.;3];10])};}
#[no_mangle]
pub fn crop_rows(i:i32,j:i32)->*const f32{
    FIELD.with(|m|{*m.borrow_mut()=field_rows(i,j);m.borrow().as_ptr().cast()})
}
