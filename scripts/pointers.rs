//! Replay the original scanner study, prepared path trials, and packaged JSON features.
use super::*;

const ROOT: &str = "docs/samples/pointers";
const DOCUMENTS: [&str; 3] = ["apache_builds", "github_events", "google_maps_api_response"];
const ORDERS: [&str; 2] = ["forward", "reverse"];

fn rounded(values: impl IntoIterator<Item = f64>) -> String {
    values
        .into_iter()
        .map(|v| {
            let value = format!("{v:.4}");
            let trimmed = value.trim_end_matches('0');
            if trimmed.ends_with('.') {
                format!("{trimmed}0")
            } else {
                trimmed.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

type Documents = BTreeMap<(String, bool), BTreeMap<String, [f64; 4]>>;

// Each document has two builds, each measured with and without the lookup helper.
fn measurements(files: [String; 2], operation: Option<&str>) -> Result<Documents> {
    let mut groups = BTreeMap::<_, [[[u64; 2]; 8]; 2]>::new();
    for (build, file) in files.iter().enumerate() {
        let input = fs::read_to_string(Path::new(ROOT).join(file))?;
        for line in input.lines() {
            let [name, op, count, trial, reps, standard, helper] =
                line.split_whitespace().collect::<Vec<_>>()[..]
            else {
                return Err(format!("malformed row in {file}").into());
            };
            let count = count.parse::<usize>()?;
            let reps = reps.parse::<usize>()?;
            let trial = trial.parse::<usize>()?;
            if !matches!(op, "read" | "edit")
                || operation.is_some_and(|s| s != op || reps < 2)
                || reps == 0
                || count == 0
                || !(1..=8).contains(&trial)
            {
                return Err(format!("unexpected trial in {file}").into());
            }
            let key = (name.to_owned(), op.to_owned(), count, reps);
            let slot = &mut groups.entry(key).or_default()[build][trial - 1];
            let pair = [standard.parse()?, helper.parse()?];
            if *slot != [0, 0] || pair.contains(&0) {
                return Err("duplicate trial or zero timing".into());
            }
            *slot = pair;
        }
    }
    let mut samples = Documents::new();
    for ((name, op, count, reps), data) in groups {
        if data.iter().flatten().flatten().any(|&v| v == 0) {
            return Err("missing timing".into());
        }
        let elapsed = std::array::from_fn(|i| {
            median(data[i / 2].iter().map(|v| v[i % 2] as f64).collect()) / reps as f64
        });
        if samples
            .entry((op, count > 1))
            .or_default()
            .insert(name, elapsed)
            .is_some()
        {
            return Err("duplicate document".into());
        }
    }
    if samples.len() != if operation.is_some() { 2 } else { 4 }
        || samples.values().any(|v| v.len() != 9)
    {
        return Err("expected nine documents per operation and lookup size".into());
    }
    Ok(samples)
}

fn report(
    profile: &str,
    order: &str,
    op: &str,
    group: &str,
    data: &BTreeMap<String, [f64; 4]>,
    packaged: bool,
) {
    let mean = |base: usize, trial: usize| {
        geomean(
            &data
                .values()
                .map(|v| v[base] / v[trial])
                .collect::<Vec<_>>(),
        )
    };
    let ratios = rounded((1..=3).map(|i| mean(0, i)));
    if packaged {
        let ms = rounded((0..4).map(|i| data.values().map(|v| v[i]).sum::<f64>() / 1e6));
        println!("{profile} {order} {op} {group} {ratios} {ms}");
        if group == "many" {
            for (name, values) in data {
                println!("{name} {}", rounded((1..=3).map(|i| values[0] / values[i])));
            }
        }
    } else {
        println!("{op} {order} {group} {ratios} {}", rounded([mean(1, 3)]));
    }
}

fn prepared(order: &str) -> Result<()> {
    let mut rows = BTreeMap::new();
    let input = fs::read_to_string(format!("{ROOT}/plan-{order}.txt"))?;
    for line in input.lines() {
        let [name, count, batch, trial, method, ns] =
            line.split_whitespace().collect::<Vec<_>>()[..]
        else {
            return Err("malformed prepared path measurement".into());
        };
        if !DOCUMENTS.contains(&name) {
            continue;
        }
        let key = (
            name,
            count.parse::<usize>()?,
            batch.parse::<usize>()?,
            trial.parse::<usize>()?,
            method.parse::<usize>()?,
        );
        let elapsed = ns.parse::<u64>()?;
        if elapsed == 0 || rows.insert(key, elapsed as f64).is_some() {
            return Err("duplicate prepared path trial or zero timing".into());
        }
    }
    if rows.len() != DOCUMENTS.len() * 5 * 3 * 8 * 4 {
        return Err("incomplete prepared path trials".into());
    }
    for count in [1, 8, 32, 128, 512] {
        for batch in [1, 4, 16] {
            let mut ratios = vec![];
            for control in [0, 2, 3] {
                let mut values = vec![];
                for name in DOCUMENTS {
                    let mut pairs = vec![];
                    for i in 0..8 {
                        let time = |method| {
                            rows.get(&(name, count, batch, i, method))
                                .ok_or("missing prepared path trial")
                        };
                        pairs.push(time(control)? / time(1)?);
                    }
                    values.push(median(pairs));
                }
                ratios.push(geomean(&values));
            }
            println!("{order} {count} {batch} {}", rounded(ratios));
        }
    }
    Ok(())
}

pub fn run() -> Result<()> {
    println!("operation run paths helper parser combined combined_over_helper");
    for op in ["read", "edit"] {
        for repeat in ["0", "1"] {
            let data = measurements(
                ["stock", "scan"].map(|label| format!("{op}-{label}-{repeat}.txt")),
                Some(op),
            )?;
            for ((_, many), samples) in data {
                report(
                    "",
                    repeat,
                    op,
                    if many { "many" } else { "one" },
                    &samples,
                    false,
                );
            }
        }
    }
    println!("order paths documents helper_vs_stock helper_vs_setup helper_vs_warm");
    for order in ORDERS {
        prepared(order)?;
    }
    println!("profile order operation paths helper parser combined stock_ms helper_ms parser_ms combined_ms");
    for profile in ["matched", "unit"] {
        for order in ORDERS {
            let data = measurements(
                ["stock", "patch"].map(|label| format!("{profile}-{order}-{label}.txt")),
                None,
            )?;
            for op in ["read", "edit"] {
                for many in [false, true] {
                    report(
                        profile,
                        order,
                        op,
                        if many { "many" } else { "one" },
                        &data[&(op.to_owned(), many)],
                        true,
                    );
                }
            }
        }
    }
    Ok(())
}
