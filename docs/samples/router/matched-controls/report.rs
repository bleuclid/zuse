use super::*;
pub(super) fn run(_: &[String]) -> Result<()> {
    for path in glob::glob("*.csv")? {
        let path = path?;
        let name = path.to_str().ok_or("CSV path is not UTF-8")?;
        let data = rows(name)?;
        let target = if name.starts_with("read") {
            "zio"
        } else {
            "hashbrown"
        };
        let mut distinct = BTreeSet::new();
        let k = format!("{target}_ns");
        for row in &data {
            let d = row.get("distinct");
            if !distinct.insert(d) {
                continue;
            }
            let mut results = vec![];
            for method in ["probe", "zmap", "std", "bstr"] {
                let a = format!("{method}_ns");
                if data[0].contains_key(&a) {
                    let group: Vec<_> = data.iter().filter(|r| r.get("distinct") == d).collect();
                    let (speed, wins) = stats(group.iter().map(|r| ratio(r, &a, &k)));
                    results.push(format!(
                        "('{method}', {}, {wins}, {})",
                        rounded(speed, 3),
                        group.len()
                    ));
                }
            }
            println!(
                "{name} {} {target} vs [{}]",
                d.map_or("all", String::as_str),
                results.join(", ")
            );
        }
    }
    Ok(())
}
