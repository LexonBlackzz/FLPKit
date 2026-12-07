// statebyname <a.flp> <b.flp> <plugin>: states of that plugin paired by channel name (rack) or VST name (wrapper);
// zlib states ([u16 3][u16 v][zlib] or [u32 v][zlib]) compared inflated
use miniz_oxide::inflate::decompress_to_vec_zlib;
fn states(p: &str, want: &str) -> Vec<(String, Vec<u8>)> {
    let b = flparser::read_input(p).unwrap();
    let (_, ev) = flparser::parse(&b).unwrap();
    let (mut chan, mut plug, mut out) = (String::new(), String::new(), Vec::new());
    for e in &ev {
        match e.id {
            64 | 236 => { chan.clear(); plug.clear(); }
            192 | 203 if chan.is_empty() => chan = flparser::text(e.data),
            201 => plug = flparser::text(e.data),
            213 if plug == want => {
                let d = e.data.to_vec();
                let key = if want == "Fruity Wrapper" {
                    let i = d.windows(4).position(|w| w == [54, 0, 0, 0]).unwrap_or(0);
                    let n = d.get(i + 4).copied().unwrap_or(0) as usize;
                    String::from_utf8_lossy(&d[(i + 12).min(d.len())..(i + 12 + n).min(d.len())]).into_owned()
                } else { chan.clone() };
                out.push((key, d));
            }
            _ => {}
        }
    }
    out
}
fn body(d: &[u8]) -> Vec<u8> {
    for o in [4usize] { if d.len() > o + 2 && d[o] == 0x78 { if let Ok(x) = decompress_to_vec_zlib(&d[o..]) { return x; } } }
    d.to_vec()
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (x, y) = (states(&a[1], &a[3]), states(&a[2], &a[3]));
    for (k, da) in &x {
        let Some((_, db)) = y.iter().find(|(kb, _)| kb == k) else { println!("{k}: only in first"); continue };
        let (ba, bb) = (body(da), body(db));
        let diffs: Vec<usize> = (0..ba.len().min(bb.len())).filter(|&i| ba[i] != bb[i]).collect();
        if std::env::var("SHOW").is_ok() {
            let show = |b: &[u8], i: usize| format!("{:02x?}", &b[i.saturating_sub(4)..(i + 8).min(b.len())]);
            for &i in diffs.iter().take(6) { println!("    @{i}: {} / {}", show(&ba, i), show(&bb, i)); }
        }
        println!("{k:28} head {:02x?}/{:02x?} body {} vs {} B, {} differing, first {:?}", &da[..4], &db[..4], ba.len(), bb.len(), diffs.len(), &diffs[..diffs.len().min(10)]);
    }
}
