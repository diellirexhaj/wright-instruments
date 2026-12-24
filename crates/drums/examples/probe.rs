//! Scratch tool: probe <id> <preset|-> <out.wav> <seconds> key:vel[:time[:held]]… [param=value]…
use wright_core::Event;
use wright_core::harness::Rig;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let spec = *wright_drums::ALL.iter().find(|s| s.id == a[0]).expect("id");
    let mut rig = Rig::new(spec, 48_000.0);
    if a[1] != "-" {
        rig = rig.preset(&a[1]);
    }
    let secs: f32 = a[3].parse().unwrap();
    let mut ev = Vec::new();
    for x in &a[4..] {
        if let Some((k, v)) = x.split_once('=') {
            if k == "play" {
                rig.run.ctx.playing = true;
                rig.run.ctx.tempo = v.parse().unwrap();
                continue;
            }
            let i = rig.run.defs.iter().position(|d| d.id == k).unwrap_or_else(|| panic!("no {k}"));
            let val = rig.run.defs[i].parse(v, rig.run.defs.len()).unwrap_or_else(|| v.parse().unwrap());
            rig = rig.with(i, val);
        } else {
            let q: Vec<f32> = x.split(':').map(|x| x.parse().unwrap()).collect();
            let t = q.get(2).copied().unwrap_or(0.0);
            if q[0] < 0.0 {
                ev.push((t, Event::Cc { ch: 0, cc: -q[0] as u8, value: q[1] }));
                continue;
            }
            ev.push((t, Event::On { key: q[0] as u8, ch: 0, vel: q[1] }));
            ev.push((t + q.get(3).copied().unwrap_or(0.1), Event::Off { key: q[0] as u8, ch: 0, vel: 0.5 }));
        }
    }
    let start = std::time::Instant::now();
    let s = rig.play(&ev, secs, None);
    println!("{}: {:.1} % of real time", a[2], start.elapsed().as_secs_f32() / secs * 100.0);
    s.write(&a[2]);
}
