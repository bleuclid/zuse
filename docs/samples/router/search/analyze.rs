use super::*;
#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Case<'a> {
    Real(&'a str, &'a str, u64, u64, u64),
    Synthetic(u64, u64, &'a str, u64),
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let input = rows(args.first().map_or("real.csv", String::as_str))?;
    let real = input[0].contains_key("dataset");
    let mut groups = BTreeMap::new();
    for r in &input {
        let seed = num(r, "seed");
        let key = if real {
            Case::Real(
                &r["dataset"],
                &r["query"],
                num(r, "hits"),
                num(r, "bytes"),
                seed,
            )
        } else {
            Case::Synthetic(num(r, "width"), num(r, "query_len"), &r["hit"], seed)
        };
        let g = groups.entry(key).or_insert_with(BTreeMap::new);
        assert!(num(r, "ns") > 0 && num(r, "rows") > 0 && num(r, "reps") > 0);
        assert!(g
            .insert((num(r, "round"), r["method"].as_str()), r)
            .is_none());
    }
    assert_eq!(groups.len(), if real { 8 } else { 16 });
    let head = if real {
        "dataset,q,hits,bytes,seed"
    } else {
        "width,q,hit,seed"
    };
    println!("{head},std_ns_row,oneshot_ns_row,reused_ns_row,std_over_oneshot,std_over_reused,oneshot_over_reused,reused_beats_std");
    for (key, g) in groups {
        assert_eq!(g.len(), 36);
        assert!(g.values().all(|r| same(
            r,
            g.values().next().unwrap(),
            &["rows", "reps", "checksum"]
        )));
        let mut by_round = [[0; 3]; 12];
        let data = ["str_find", "memmem_find", "finder_batch"].map(|method| {
            let mut slots = [0; 3];
            let times: Vec<_> = (0..12)
                .map(|i| {
                    let row = g[&(i, method)];
                    let slot = num(row, "slot") as usize;
                    slots[slot] += 1;
                    by_round[i as usize][slot] += 1;
                    ratio(row, "ns", "rows") / num(row, "reps") as f64
                })
                .collect();
            assert_eq!(slots, [4; 3]);
            times
        });
        assert_eq!(by_round, [[1; 3]; 12]);
        match key {
            Case::Real(d, q, h, b, s) => print!("{d},{q},{h},{b},{s}"),
            Case::Synthetic(w, q, h, s) => print!("{w},{q},{h},{s}"),
        }
        for xs in &data {
            print!(",{:.2}", median(xs.clone()));
        }
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            let (speed, _) = stats(data[a].iter().zip(&data[b]).map(|(x, y)| x / y));
            print!(",{speed:.3}");
        }
        println!(
            ",{}",
            data[0].iter().zip(&data[2]).filter(|(a, b)| a > b).count()
        );
    }
    Ok(())
}
