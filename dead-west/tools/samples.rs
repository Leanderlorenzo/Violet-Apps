// Extract short cues from Outlands' stereo mixer for the browser sound sprite.
fn nightwire() {
    use std::io::Write;
    use Cue::*;
    let mut out = std::io::BufWriter::new(std::fs::File::create("mix.raw").unwrap());
    let mut time=0;
    let mut mix=crate::sound::Music::new();
    let mut record=|id:&str, ms:usize, events:&[Cue]|{
        mix.render(&mut [0i16;32],0);
        for &e in events { mix.cue(e); }
        let mut buf=vec![0i16;96*ms];
        mix.render(&mut buf,8);
        for (i,pair) in buf.chunks_exact(2).enumerate(){
            let gain=((48*ms-i) as f32 / (ms as f32*10.)).min(1.);
            out.write_all(&(((pair[0] as f32 +pair[1] as f32)*gain*0.5) as i16).to_le_bytes()).unwrap();
        }
        out.write_all(&[0;3840]).unwrap();
        println!("{} {} {}",id,time,ms);
        time+=ms+40;
    };
    for i in 0..3 {

        record("hit",360,&[Human(0,false)]);
        record("drop",480,&[Rupture(true,0),Human(0,true)]);
        record("land",300,&[Land(0,true)]);
        record("trot",285,&[Tread(0,24,i)]);
        record("cry",840,&[Cry(0,i+4)]);
    }
    for (i,&gun) in RACK.iter().enumerate(){
        let ms=[980,1450,1290,1180,1410,1390,2130,1780][i];
        for _ in 0..3{
            record(&format!("fire{i}"),if i==7||i==6{325}else{590},&[Shot(gun)]);
        }
        record(&format!("load{i}"),ms as usize+50,&[Handle(gun,ms)]);
        record(&format!("set{i}"),285,&[Settle(gun)]);
    }
    for k in [7,8,9]{
        record("howl",1420,&[Snarl(0,k)]);
        record("skitter",390,&[Claws(0,54,k)]);
        record("wet",475,&[Hit(0),Rupture(false,0)]);
        record("angry",840,&[Voice(0,k,1)]);
        record("gulp",570,&[Gulp,Rupture(true,0)]);
        record("die",1540,&[Voice(0,k,2),Rupture(false,0)]);
        record("crit",390,&[Crit(0)]);
    }
    record("warning",1650,&[Boss]);
    record("cry",810,&[Cry(0,7)]);
    record("cry",840,&[Cry(0,8)]);
    record("crash",710,&[Groundfall,Land(0,false)]);
    record("click",285,&[Settle(RACK[0])]);
    record("damage",830,&[Damage]);
    record("clear",820,&[Clear]);
    record("gift",700,&[Gift]);
    record("fail",1450,&[Death]);
    record("call",850,&[Nicker]);
    record("hoof",250,&[Hoof(0)]);
    record("hoof",280,&[Hoof(1)]);
}
