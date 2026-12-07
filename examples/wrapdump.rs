// wrapdump <file.flp>: Fruity Wrapper states (213 after a 201 that starts with a u32 kind): kind, records, 53's head
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = flparser::read_input(&a[1]).unwrap();
    let (_, ev) = flparser::parse(&b).unwrap();
    let mut name = String::new();
    for e in &ev {
        if e.id == 201 { name = flparser::text(e.data); }
        if e.id != 213 || e.data.len() < 16 { continue; }
        let kind = u32::from_le_bytes(e.data[..4].try_into().unwrap());
        if kind > 20 { continue; }
        let (mut o, mut recs) = (4, Vec::new());
        while o + 12 <= e.data.len() {
            let id = u32::from_le_bytes(e.data[o..o + 4].try_into().unwrap());
            let n = u64::from_le_bytes(e.data[o + 4..o + 12].try_into().unwrap()) as usize;
            if o + 12 + n > e.data.len() { recs.push(format!("BAD {id} len {n}")); break; }
            let d = &e.data[o + 12..o + 12 + n];
            let s = if id == 54 { String::from_utf8_lossy(d).into_owned() } else if id == 53 || id == 2 { d.iter().take(16).map(|x| format!("{x:02x}")).collect() } else { n.to_string() };
            recs.push(format!("{id}:{s}"));
            o += 12 + n;
        }
        println!("{name:20} kind {kind} {}", recs.join(" "));
    }
}
