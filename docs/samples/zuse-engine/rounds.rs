//! Recompute all curves using the same apps and inputs in every round.
use super::*;
pub fn curves() -> Result<Vec<[f64; 3]>> {
    let mut by = BTreeMap::new();
    let mut apps = BTreeSet::new();
    for row in load("rounds_ns")? {
        let app = row["app"].clone();
        apps.insert(app.clone());
        let round = row["round"].parse::<usize>()?;
        let pair = (row["input"].clone(), row["repeat"].parse::<usize>()?);
        let values = [
            row["original"].parse::<u64>()?,
            row["plain"].parse()?,
            row["zuse"].parse()?,
        ];
        assert!(!values.contains(&0));
        let group = by.entry((app, round)).or_insert_with(BTreeMap::new);
        assert!(group.insert(pair, values).is_none());
    }
    let finalists: BTreeSet<_> = load("applications")?
        .into_iter()
        .filter(|r| !r["XP"].is_empty())
        .map(|r| r["app"].clone())
        .collect();
    assert_eq!(
        finalists.difference(&apps).collect::<Vec<_>>(),
        ["s50p11", "s50p33"]
    );
    assert_eq!(apps.len(), 61);
    assert_eq!(by.len(), 610);
    for app in &apps {
        let first = &by[&(app.clone(), 1)];
        assert_eq!(first.len(), 12);
        assert_eq!(
            first
                .keys()
                .map(|(name, _)| name)
                .collect::<BTreeSet<_>>()
                .len(),
            3
        );
        assert!(first.keys().all(|(_, i)| *i < 4));
        for k in 2..=10 {
            let current = &by[&(app.clone(), k)];
            assert_eq!(current.len(), first.len());
            for (key, v) in first {
                assert_eq!(current[key][0], v[0])
            }
        }
    }
    let mut result = vec![[1.; 3]];
    for k in 1..=10 {
        result.push([(0, 1), (0, 2), (1, 2)].map(|(i, j)| {
            geomean(
                &apps
                    .iter()
                    .map(|a| {
                        median(
                            by[&(a.clone(), k)]
                                .values()
                                .map(|v| v[i] as f64 / v[j] as f64)
                                .collect(),
                        )
                    })
                    .collect::<Vec<_>>(),
            )
        }));
    }
    Ok(result)
}
