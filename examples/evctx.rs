// evctx <file.flp> <id>: each event of that id with the 3 events before and after
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = flparser::read_input(&a[1]).unwrap();
    let want: u8 = a[2].parse().unwrap();
    let (_, ev) = flparser::parse(&b).unwrap();
    let show = |e: &flparser::Event| format!("{}:{}", e.id, e.data.iter().take(12).map(|x| format!("{x:02x}")).collect::<String>());
    for (k, _) in ev.iter().enumerate().filter(|(_, e)| e.id == want) {
        let ctx: Vec<String> = ev[k.saturating_sub(3)..(k + 4).min(ev.len())].iter().map(show).collect();
        println!("#{k} {}", ctx.join("  "));
    }
}
