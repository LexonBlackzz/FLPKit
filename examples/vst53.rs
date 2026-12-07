// vst53 <file.flp> <vst name>: record 53 (VST3 data) sub-records of that wrapper: ids, sizes, heads
fn recs(d: &[u8]) -> Vec<(u32, &[u8])> {
    let (mut o, mut out) = (0, Vec::new());
    while o + 12 <= d.len() {
        let id = u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        let n = u64::from_le_bytes(d[o + 4..o + 12].try_into().unwrap()) as usize;
        if o + 12 + n > d.len() { out.push((u32::MAX, &d[o..])); break; }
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
        if e.id != 213 || name != "Fruity Wrapper" { continue; }
        let top = recs(&e.data[4..]);
        let Some(vst) = top.iter().find(|r| r.0 == 54).map(|r| String::from_utf8_lossy(r.1).into_owned()) else { continue };
        if !vst.starts_with(&a[2]) { continue; }
        let r53 = top.iter().find(|r| r.0 == 53).unwrap().1;
        println!("{vst}: 53 = {} B, head {:02x?}", r53.len(), &r53[..4]);
        for (i, s) in recs(&r53[4..]) {
            println!("   sub {i} len {} {:02x?}", s.len(), &s[..s.len().min(24)]);
        }
    }
}
