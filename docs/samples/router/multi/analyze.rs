use super::*;
pub(super) fn run(args: &[String]) -> Result<()> {
    let input = rows(args.first().map_or("repeat.csv", String::as_str))?;
    let mut groups = BTreeMap::new();
    for row in &input {
        let key = (
            &row["split"],
            num(row, "patterns"),
            num(row, "rows"),
            num(row, "hits"),
        );
        let g = groups.entry(key).or_insert_with(BTreeMap::new);
        assert_eq!(
            num(row, "checksum"),
            key.3.checked_mul(num(row, "reps")).unwrap()
        );
        assert!(num(row, "ns") > 0 && num(row, "reps") > 0);
        assert!(g
            .insert((row["method"].as_str(), num(row, "round")), row)
            .is_none());
    }
    assert_eq!(groups.len(), 6);
    println!("split,patterns,rows,hits,mode,finder_us,ac_us,finder_over_ac,ac_wins");
    for ((split, patterns, count, hits), g) in groups {
        assert_eq!(g.len(), 48);
        for mode in ["reuse", "setup"] {
            let [finder, ac] = ["finder", "ac"].map(|method| {
                let id = format!("{method}_{mode}");
                let mut slots = [0; 4];
                let times: Vec<_> = (0..12)
                    .map(|i| {
                        let r = g[&(id.as_str(), i)];
                        slots[num(r, "slot") as usize] += 1;
                        ratio(r, "ns", "reps") / 1000.
                    })
                    .collect();
                assert_eq!(slots, [3; 4]);
                times
            });
            let (speed, wins) = stats(finder.iter().zip(&ac).map(|(x, y)| x / y));
            println!(
                "{split},{patterns},{count},{hits},{mode},{},{},{},{wins}",
                rounded(median(finder), 3),
                rounded(median(ac), 3),
                rounded(speed, 3)
            );
        }
    }
    Ok(())
}
