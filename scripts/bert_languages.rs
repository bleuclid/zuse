//! Regenerate or check the language table from the same pairs as the ID report.
use super::bert_ids::{means, scores};
use super::*;

fn pair([first, second]: [f64; 2]) -> String {
    format!("{first:.2}× / {second:.2}×")
}

fn table() -> Result<String> {
    let columns = ["bert", "minilm", "mbert-cased", "mbert-uncased"]
        .into_iter()
        .map(scores)
        .collect::<Result<Vec<_>>>()?;
    let mut lines = vec![
        "| Language | Rows | BERT uncased | MiniLM | mBERT cased | mBERT uncased |".to_owned(),
        "|:--|--:|--:|--:|--:|--:|".to_owned(),
    ];
    let mut locales = BTreeSet::new();
    let mut total = 0u64;
    let mut data = csv::Reader::from_path("docs/samples/bert-languages.csv")?;
    for (i, row) in data.deserialize::<Row>().enumerate() {
        let row = row?;
        let count: u32 = row["rows"].parse()?;
        if i >= 31
            || row["file_id"].parse::<usize>()? != i + 1
            || !locales.insert(row["locale"].clone())
        {
            return Err(format!("invalid language entry {}", i + 1).into());
        }
        if i == 19 && (row["locale"] != "zh_TW" || count != 3923) {
            return Err("unexpected Traditional Chinese input".into());
        }
        total += u64::from(count);
        match i {
            0 => lines.push("| **Locale text** | | | | | |".into()),
            20 => lines.push("| **Wikipedia** | | | | | |".into()),
            _ => {}
        }
        let rows = if count >= 1000 {
            format!("{},{:03}", count / 1000, count % 1000)
        } else {
            count.to_string()
        };
        let cells = columns
            .iter()
            .map(|c| pair(c[i]))
            .collect::<Vec<_>>()
            .join(" | ");
        lines.push(format!("| {} | {rows} | {cells} |", row["language"]));
    }
    if locales.len() != 31 || total != 123907 {
        return Err("unexpected language count or total rows".into());
    }
    let averages = columns
        .iter()
        .map(|c| pair(means(&c[..31])))
        .collect::<Vec<_>>()
        .join(" | ");
    lines.push(format!("| **All 31 files** | 123,907 | {averages} |"));
    Ok(lines.join("\n"))
}

pub fn run(check: bool) -> Result<()> {
    let report = table()?;
    if check {
        if !fs::read_to_string("zuse-toolkit/ztoken/LANGUAGES.md")?.contains(&report) {
            return Err("zuse-toolkit/ztoken/LANGUAGES.md differs from measured timings".into());
        }
        println!("Verified 31 files across four models and two orders.");
    } else {
        println!("{report}");
    }
    Ok(())
}
