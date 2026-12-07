// statepair <a.flp> <b.flp>: pairs plugin states (201 name + 213) in file order and reports how each pair differs
fn states(p: &str) -> Vec<(String, Vec<u8>)> {
    let b = flparser::read_input(p).unwrap();
    let (_, ev) = flparser::parse(&b).unwrap();
    let mut name = String::new();
    let mut out = Vec::new();
    for e in &ev {
        if e.id == 201 { name = flparser::text(e.data); }
        if e.id == 213 && !name.is_empty() { out.push((name.clone(), e.data.to_vec())); }
    }
    out
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (x, y) = (states(&a[1]), states(&a[2]));
    println!("{} vs {} states", x.len(), y.len());
    for (k, ((na, da), (nb, db))) in x.iter().zip(&y).enumerate() {
        if na != nb { println!("#{k} name differs: {na} / {nb}"); continue; }
        if da == db { println!("#{k} {na}: identical ({} B)", da.len()); continue; }
        let diffs: Vec<usize> = (0..da.len().min(db.len())).filter(|&i| da[i] != db[i]).collect();
        println!("#{k} {na}: {} B vs {} B, {} differing bytes, first at {:?}", da.len(), db.len(), diffs.len(), &diffs[..diffs.len().min(8)]);
    }
}
