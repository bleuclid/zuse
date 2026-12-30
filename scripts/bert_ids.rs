//! Warm token-ID timings against tokenizers 1.0.0.
use super::*;

/// One file, measured in both execution orders. Zero marks a missing round.
struct Trials<const N: usize>([[f64; N]; 2]);

impl<const N: usize> Default for Trials<N> {
    fn default() -> Self {
        Self([[0.; N]; 2])
    }
}

impl<const N: usize> Trials<N> {
    fn record(&mut self, row: &Row, stock: &str, trial: &str) -> Result<()> {
        let order: usize = row["order"].parse()?;
        let round: usize = row["round"].parse()?;
        if !(1..=2).contains(&order) || !(1..=N).contains(&round) {
            return Err(format!("unexpected order {order} or round {round}").into());
        }
        let slot = &mut self.0[order - 1][round - 1];
        let before: u64 = row[stock].parse()?;
        let after: u64 = row[trial].parse()?;
        if *slot != 0. || before == 0 || after == 0 {
            return Err(
                format!("duplicate or invalid timing at order {order}, round {round}").into(),
            );
        }
        *slot = before as f64 / after as f64;
        Ok(())
    }

    fn scores(self) -> Result<[f64; 2]> {
        if self.0.iter().flatten().any(|v| *v == 0.) {
            return Err("incomplete timing pairs".into());
        }
        Ok(self.0.map(|values| median(values.to_vec())))
    }
}

/// The multilingual files stop at 31. BERT and MiniLM also include five books.
pub(super) fn scores(model: &str) -> Result<Vec<[f64; 2]>> {
    let count = if matches!(model, "bert" | "minilm") {
        36
    } else {
        31
    };
    let mut files = BTreeMap::<usize, Trials<6>>::new();
    for row in csv::Reader::from_path(format!("docs/samples/{model}-v1.csv"))?.deserialize::<Row>()
    {
        let row = row?;
        let id: usize = row["file_id"].parse()?;
        let group = match id {
            1..=20 => "locales",
            21..=31 => "wiki",
            32..=36 if count == 36 => "books",
            _ => return Err(format!("unexpected {model} file {id}").into()),
        };
        if row["group"] != group {
            return Err(format!("expected {group} for {model} file {id}").into());
        }
        files
            .entry(id)
            .or_default()
            .record(&row, "released_ns", "development_ns")?;
    }
    if files.len() != count {
        return Err(format!("expected {count} files for {model}").into());
    }
    files.into_values().map(Trials::scores).collect()
}

pub(super) fn means(files: &[[f64; 2]]) -> [f64; 2] {
    [0, 1].map(|order| geomean(&files.iter().map(|v| v[order]).collect::<Vec<_>>()))
}

fn han() -> Result<()> {
    println!("bert-han.csv");
    let mut models = BTreeMap::<String, BTreeMap<String, Trials<8>>>::new();
    let mut checks = BTreeMap::new();
    for row in csv::Reader::from_path("docs/samples/bert-han.csv")?.deserialize::<Row>() {
        let row = row?;
        let model = &row["model"];
        let source = &row["source"];
        let output = (
            row["rows"].parse::<u32>()?,
            row["tokens"].parse::<u64>()?,
            row["id_sha256"].clone(),
        );
        let check = checks
            .entry((model.clone(), source.clone()))
            .or_insert_with(|| output.clone());
        if *check != output {
            return Err(format!("inconsistent {model} output for {source}").into());
        }
        models
            .entry(model.clone())
            .or_default()
            .entry(source.clone())
            .or_default()
            .record(&row, "release_ns", "zuse_ns")?;
    }
    for model in ["chinese", "cased", "uncased"] {
        let sources = models.remove(model).ok_or("missing Han model")?;
        let rows: u64 = checks
            .iter()
            .filter(|((name, _), _)| name == model)
            .map(|(_, v)| u64::from(v.0))
            .sum();
        if sources.len() != 4 || rows != 2077 {
            return Err(format!("incomplete Han data for {model}").into());
        }
        let files = sources
            .into_values()
            .map(Trials::scores)
            .collect::<Result<Vec<_>>>()?;
        for (i, speed) in means(&files).into_iter().enumerate() {
            println!("{} {model} {speed:.4}x", i + 1);
        }
    }
    if !models.is_empty() {
        return Err("unexpected Han model".into());
    }
    Ok(())
}

pub fn run() -> Result<()> {
    for model in ["bert", "minilm"] {
        println!("{model}-v1.csv");
        let files = scores(model)?;
        for order in 0..2 {
            for (name, group) in [
                ("locales", &files[..20]),
                ("wiki", &files[20..31]),
                ("books", &files[31..]),
                ("all", &files[..]),
            ] {
                println!(
                    "{} {name} {} {:.4}x",
                    order + 1,
                    group.len(),
                    means(group)[order]
                );
            }
        }
    }
    han()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_each_pair_once_in_both_orders() -> Result<()> {
        let mut row: Row = [("order", "1"), ("round", "1"), ("old", "8"), ("new", "0")]
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        let mut t = Trials::<1>::default();
        assert!(t.record(&row, "old", "new").is_err());
        row.insert("new".into(), "4".into());
        t.record(&row, "old", "new")?;
        assert!(t.record(&row, "old", "new").is_err());
        assert!(t.scores().is_err());
        Ok(())
    }
}
