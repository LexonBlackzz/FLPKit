// evsizes <file.flp>...: per event id, count and the set of data sizes (first 6), one line per id
fn main() {
    for p in std::env::args().skip(1) {
        let b = flparser::read_input(&p).unwrap();
        let (_, ev) = flparser::parse(&b).unwrap();
        let mut m: std::collections::BTreeMap<u8, (usize, std::collections::BTreeSet<usize>)> = Default::default();
        for e in &ev { let x = m.entry(e.id).or_default(); x.0 += 1; x.1.insert(e.data.len()); }
        println!("== {p}");
        for (id, (n, s)) in m { println!("{id} {n} {:?}", s.iter().take(6).collect::<Vec<_>>()); }
    }
}
