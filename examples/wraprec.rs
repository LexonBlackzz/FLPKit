// wraprec <file.flp>: per wrapper, records 30/31/32 (offset in the state and hex)
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = flparser::read_input(&a[1]).unwrap();
    let (_, ev) = flparser::parse(&b).unwrap();
    let mut name = String::new();
    for e in &ev {
        if e.id == 201 { name = flparser::text(e.data); }
        if e.id != 213 || name != "Fruity Wrapper" { continue; }
        let d = e.data;
        let mut o = 4;
        let mut line = format!("kind {}", d[0]);
        while o + 12 <= d.len() {
            let id = u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
            let n = u64::from_le_bytes(d[o + 4..o + 12].try_into().unwrap()) as usize;
            if [30, 31, 32].contains(&id) { line += &format!(" {id}@{}:{:02x?}", o + 12, &d[o + 12..o + 12 + n]); }
            if id == 54 { line += &format!(" {}", String::from_utf8_lossy(&d[o + 12..o + 12 + n])); }
            o += 12 + n;
        }
        println!("{line}");
    }
}
