// patchwires <file.flp>: the first Patcher's non-plugin record groups (connections etc.) as sub-record hex
fn recs(d: &[u8]) -> Vec<(u32, &[u8])> {
    let (mut o, mut out) = (0, Vec::new());
    while o + 12 <= d.len() {
        let id = u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        let n = u64::from_le_bytes(d[o + 4..o + 12].try_into().unwrap()) as usize;
        if o + 12 + n > d.len() { break; }
        out.push((id, &d[o + 12..o + 12 + n]));
        o += 12 + n;
    }
    out
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = flparser::read_input(&a[1]).unwrap();
    let (_, ev) = flparser::parse(&b).unwrap();
    let mut name = String::new();
    for e in &ev {
        if e.id == 201 { name = flparser::text(e.data); }
        if e.id != 213 || name != "Patcher" { continue; }
        for (id, r) in recs(&e.data[4..]) {
            let subs = recs(r);
            if id == 0 && subs.first().is_some_and(|s| s.0 == 5000) {
                println!("plugin {:02x?}", &subs[0].1[..12]);
                continue;
            }
            if id != 0 { println!("rec {id} {:02x?}", &r[..r.len().min(40)]); continue; }
            let s: Vec<String> = subs.iter().map(|(i, x)| format!("{i}:{:02x?}", x)).collect();
            println!("group {}", s.join(" "));
        }
        break;
    }
}
