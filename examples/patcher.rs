// patcher <file.flp>: Patcher states: each inner plugin's sub-records (ids, sizes, text, heads)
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
        println!("== Patcher {} bytes", e.data.len());
        for (id, r) in recs(&e.data[4..]) {
            if id != 0 || r.len() < 12 || r[0] != 0x88 { continue; }
            let sub: Vec<String> = recs(r).iter().map(|(i, s)| {
                let t = flparser::text(s);
                let show = if t.chars().count() > 1 && t.chars().all(|c| !c.is_control()) && s.len() < 80 { format!("'{t}'") } else { format!("{:02x?}", &s[..s.len().min(8)]) };
                format!("{i}:{}={show}", s.len())
            }).collect();
            println!("  inner {}", sub.join(" "));
        }
    }
}
