// dumpstate <file.flp> <plugin> <out-prefix>: writes each state of that plugin to <out-prefix><k>.bin
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = flparser::read_input(&a[1]).unwrap();
    let (_, ev) = flparser::parse(&b).unwrap();
    let (mut name, mut k) = (String::new(), 0);
    for e in &ev {
        if e.id == 201 { name = flparser::text(e.data); }
        if e.id == 213 && name == a[2] { std::fs::write(format!("{}{k}.bin", a[3]), e.data).unwrap(); k += 1; }
    }
    println!("{k} states");
}
