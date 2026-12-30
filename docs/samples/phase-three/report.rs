//! Select the fastest independent control by median time, then compare matched rounds.
use super::*;

#[derive(Default)]
struct Round {
    reps: Option<u64>,
    slots: BTreeSet<usize>,
    times: BTreeMap<String, f64>,
}

impl Round {
    fn add(&mut self, r: &Row) -> Result<()> {
        let reps = r
            .get("reps")
            .or_else(|| r.get("loops"))
            .ok_or("missing repetitions")?
            .parse::<u64>()?;
        if reps == 0 || *self.reps.get_or_insert(reps) != reps {
            return Err("mismatched repetitions".into());
        }
        if let Some(method) = r.get("method") {
            self.slots.insert(r["slot"].parse()?);
            self.insert(method, &r["ns"])?;
        } else {
            for (field, value) in r {
                if let Some(method) = field.strip_suffix("_ns") {
                    self.insert(method, value)?;
                }
            }
        }
        Ok(())
    }

    fn insert(&mut self, method: &str, value: &str) -> Result<()> {
        if self.times.insert(method.to_owned(), time(value)?).is_some() {
            return Err(format!("duplicate {method} timing").into());
        }
        Ok(())
    }
}

fn compare(
    topic: &str,
    seed: &str,
    rows: &[Row],
    expected: usize,
) -> Result<(String, f64, usize, usize)> {
    let mut data = BTreeMap::<usize, Round>::new();
    for row in rows {
        if row["seed"] != seed {
            return Err("seed differs from filename".into());
        }
        data.entry(row["round"].parse()?).or_default().add(row)?;
    }
    let methods = &data.values().next().ok_or("empty case")?.times;
    let count = if topic == "search" {
        4 * methods.len()
    } else {
        expected
    };
    let start = usize::from(!matches!(topic, "search" | "sort"));
    if data.keys().copied().ne(start..start + count) {
        return Err("missing rounds".into());
    }
    for round in data.values() {
        if round.times.keys().ne(methods.keys())
            || (start == 0 && round.slots.iter().copied().ne(0..methods.len()))
        {
            return Err("inconsistent methods or slots".into());
        }
    }
    let candidate = if topic == "search" {
        "adaptive"
    } else {
        "zuse"
    };
    if !methods.contains_key(candidate) {
        return Err("missing candidate timing".into());
    }
    let (best, _) = methods
        .keys()
        .filter(|m| !matches!(m.as_str(), "adaptive" | "pair_set" | "zuse"))
        .map(|m| (m, median(data.values().map(|r| r.times[m]).collect())))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or("no independent controls")?;
    let ratios: Vec<_> = data
        .values()
        .map(|r| r.times[best] / r.times[candidate])
        .collect();
    let wins = ratios.iter().filter(|&&x| x > 1.).count();
    Ok((best.clone(), median(ratios), wins, count))
}

pub(super) fn run(dir: &Path) -> Result<()> {
    let mut out = csv::Writer::from_writer(std::io::stdout().lock());
    out.write_record([
        "topic", "seed", "case", "patterns", "control", "ratio", "wins", "rounds",
    ])?;
    for (topic, count, n) in [
        ("decimal", 7, 24),
        ("search", 20, 32),
        ("sort", 19, 28),
        ("utf8", 46, 20),
    ] {
        for path in files(&dir.join(topic), true)? {
            let seed = seed(&path)?;
            let mut data = csv::Reader::from_path(&path)?;
            let key = |row: &Row| {
                Ok((
                    row["case"].clone(),
                    row.get("patterns").cloned().unwrap_or_default(),
                ))
            };
            for ((case, patterns), rows) in groups(&mut data, key, count)? {
                let (best, ratio, wins, rounds) = compare(topic, seed, &rows, n)
                    .map_err(|e| format!("{} {case}: {e}", path.display()))?;
                out.write_record([
                    topic,
                    seed,
                    &case,
                    &patterns,
                    &best,
                    &format!("{ratio:.4}"),
                    &wins.to_string(),
                    &rounds.to_string(),
                ])?;
            }
        }
    }
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_matched_control_and_slots() -> Result<()> {
        let row = |method: &str, slot: &str, ns: &str| -> Row {
            [
                ("method", method),
                ("slot", slot),
                ("ns", ns),
                ("round", "0"),
                ("reps", "5"),
                ("seed", "1"),
            ]
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect()
        };
        let mut rows = [
            row("slow", "0", "90"),
            row("fast", "1", "40"),
            row("zuse", "2", "20"),
        ];
        assert_eq!(
            compare("sort", "1", &rows, 1)?,
            ("fast".to_owned(), 2., 1, 1)
        );
        rows[2] = row("zuse", "1", "20");
        assert!(compare("sort", "1", &rows, 1).is_err());
        rows[2] = row("slow", "2", "20");
        assert!(compare("sort", "1", &rows, 1).is_err());
        Ok(())
    }
}
