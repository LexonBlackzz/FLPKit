// stver <file.flp>...: plugin name -> first u32 of its 213 state (version), with the state size
fn main() {
    for p in std::env::args().skip(1) {
        let Ok(b) = flparser::read_input(&p) else { continue };
        let Ok((_, ev)) = flparser::parse(&b) else { continue };
        let mut name = String::new();
        for e in &ev {
            if e.id == 201 { name = flparser::text(e.data); }
            if e.id == 213 && e.data.len() >= 4 && !name.is_empty() {
                println!("{}\t{}\t{}", name, u32::from_le_bytes(e.data[..4].try_into().unwrap()), e.data.len());
            }
        }
    }
}
