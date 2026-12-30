use std::time::Instant;
mod stats;

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let (n, mut seed) = match mode.as_str() {
        "train" | "profile" => (800_000, 123_u64),
        "validation" => (620_001, 985),
        "final" => (940_003, 8312),
        _ => panic!("unknown workload"),
    };
    let mut values: Vec<u32> = (0..n)
        .map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as u32
        })
        .collect();
    let mut sample = values[..n / 4].to_vec();
    let start = Instant::now();
    let high = std::hint::black_box(stats::highest(&mut values));
    let first = start.elapsed().as_nanos();
    let middle = std::hint::black_box(stats::middle(&mut sample));
    let total = start.elapsed().as_nanos();
    if mode == "profile" {
        let pct = 100.0 * first as f64 / total as f64;
        println!(
            r#"{{"source":"timed statistics stages","bottlenecks":[
            {{"id":"highest","location":"src/stats.rs highest","resource":"CPU","query":"top-k-selection","share_pct":{},"evidence":"{} ns"}},
            {{"id":"middle","location":"src/stats.rs middle","resource":"CPU","query":"top-k-selection","share_pct":{},"evidence":"{} ns"}}]}}"#,
            pct,
            first,
            100.0 - pct,
            total - first
        );
    } else {
        println!("{high} {middle}");
    }
}

#[test]
fn matches_sort() {
    for mut v in [vec![1], vec![5, 2, 5, 2], vec![0, u32::MAX, 17]] {
        let mut expected = v.clone();
        expected.sort_unstable();
        assert_eq!(stats::middle(&mut v.clone()), expected[v.len() / 2]);
        assert_eq!(stats::highest(&mut v), *expected.last().unwrap());
    }
}
