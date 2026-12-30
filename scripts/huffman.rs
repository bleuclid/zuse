//! Verify matched frames and compare decoder-specific formats separately.
use super::*;
type Methods = BTreeMap<String, BTreeMap<String, f64>>;
fn samples(m: &Methods, method: &str) -> f64 {
    median(m[method].values().copied().collect())
}
pub fn run() -> Result<()> {
    for trial in ["A", "B"] {
        let mut cases: Vec<([&str; 4], Methods)> = vec![];
        let mut order = BTreeMap::new();
        let text = fs::read_to_string(format!("docs/samples/huffman/{trial}.txt"))?;
        for line in text.lines() {
            let [name, n, size, streams, r, m, t]: [&str; 7] = line
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .expect("decoder row");
            let key = [name, n, size, streams];
            let i = cases.iter().position(|x| x.0 == key).unwrap_or_else(|| {
                cases.push((key, Methods::new()));
                cases.len() - 1
            });
            if !cases[i].1.contains_key(m) {
                order.insert((i, m), order.len());
            }
            assert!(cases[i]
                .1
                .entry(m.into())
                .or_default()
                .insert(r.into(), coverage::positive(t)?)
                .is_none());
        }
        assert_eq!(cases.len(), 10);
        for (i, (case, methods)) in cases.into_iter().enumerate() {
            assert!(methods.values().all(|v| v.len() == 16));
            let base = samples(&methods, "huffx");
            let mut names: Vec<_> = methods.keys().collect();
            names.sort_by_key(|k| order[&(i, k.as_str())]);
            let ratios = names
                .into_iter()
                .filter(|m| *m != "huffx")
                .map(|m| format!("'{m}': {}", decimal(samples(&methods, m) / base, 4)))
                .collect::<Vec<_>>();
            println!("{trial} {} {{{}}}", case[0], ratios.join(", "));
        }
    }
    let mut lanes: BTreeMap<String, Methods> = BTreeMap::new();
    for line in fs::read_to_string("docs/samples/lane.txt")?.lines() {
        let [src, method, _, trial, ns]: [&str; 5] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .expect("lane row");
        if matches!(method, "original" | "HUF") {
            let file = Path::new(src).file_name().unwrap().to_str().unwrap();
            assert!(lanes
                .entry(file.into())
                .or_default()
                .entry(method.into())
                .or_default()
                .insert(trial.into(), coverage::positive(ns)?)
                .is_none());
        }
    }
    assert_eq!(lanes.len(), 6);
    let mut ratios = vec![];
    for (name, methods) in lanes {
        assert_eq!(methods["HUF"].len(), 12);
        assert!(methods["HUF"].keys().eq(methods["original"].keys()));
        let ratio = samples(&methods, "original") / samples(&methods, "HUF");
        ratios.push(ratio);
        println!("{name} Zstandard HUF vs huffx {ratio:.4}x");
    }
    ratios.sort_by(f64::total_cmp);
    assert_eq!(format!("{:.2} {:.2}", ratios[0], ratios[5]), "1.12 1.26");
    Ok(())
}
