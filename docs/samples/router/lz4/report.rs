use super::*;
const SAMPLES: [(&str, u64, u64, [u64; 2]); 2] = [
    ("globs/paths.txt", 2270905748, 10814, [6793, 4148]),
    ("valid/confirm.csv", 2567246074, 33419, [27927, 17188]),
];
const ORDERS: [&str; 6] = [
    "rust-bulk-flex",
    "flex-bulk-rust",
    "bulk-flex-rust",
    "rust-flex-bulk",
    "flex-rust-bulk",
    "bulk-rust-flex",
];
fn fresh(file: &str, run: &str) -> Result<Vec<Row>> {
    let raw = rows(file)?;
    assert_eq!(raw.len(), 432);
    let keys = [
        "file",
        "chunk",
        "spare",
        "blocks",
        "raw_bytes",
        "wire_bytes",
        "round",
        "loops",
    ];
    let mut data = vec![];
    for group in raw.chunk_by(|a, b| same(a, b, &keys)) {
        assert_eq!(group.len(), 3);
        let mut row = Row::new();
        for k in keys {
            row.insert(k.into(), group[0][k].clone());
        }
        let mut methods = vec![];
        for (i, x) in group.iter().enumerate() {
            assert_eq!(x["position"], i.to_string());
            methods.push(x["method"].as_str());
            row.insert(format!("{}_ns", x["method"]), x["ns"].clone());
        }
        row.insert("run".into(), run.into());
        row.insert("order".into(), methods.join("-"));
        data.push(row);
    }
    Ok(data)
}
pub(super) fn run(args: &[String]) -> Result<()> {
    for (name, checksum, size, _) in SAMPLES {
        let file = fs::File::open(Path::new("..").join(name))?;
        let result = std::process::Command::new("cksum").stdin(file).output()?;
        assert!(result.status.success());
        let actual = std::str::from_utf8(&result.stdout)?
            .split_whitespace()
            .map(str::parse::<u64>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert_eq!(actual, [checksum, size]);
    }
    let data = match args {
        [] => rows("rounds.csv")?,
        [screen, confirm] => {
            let mut data = fresh(screen, "screen")?;
            data.extend(fresh(confirm, "confirm")?);
            data
        }
        _ => return Err("lz4 expects either no files or a screen and a confirmation file".into()),
    };
    assert_eq!(data.len(), 288);
    let mut wins = 0;
    println!("run file chunk spare forward/flex bulk/flex wins");
    for run in ["screen", "confirm"] {
        for (file, _, size, wire) in SAMPLES {
            for (chunk, wire_bytes) in [128, 4096].into_iter().zip(wire) {
                for spare in [0, 64] {
                    let mut pairs = vec![];
                    for r in &data {
                        if r["run"] != run
                            || r["file"] != file
                            || num(r, "chunk") != chunk
                            || num(r, "spare") != spare
                        {
                            continue;
                        }
                        let i = pairs.len();
                        assert_eq!(num(r, "round"), i as u64);
                        assert_eq!(
                            r["order"],
                            ORDERS[(i + 3 * usize::from(run == "confirm")) % 6]
                        );
                        assert_eq!(num(r, "loops"), 1000);
                        assert_eq!(num(r, "blocks"), size.div_ceil(chunk));
                        assert_eq!(num(r, "raw_bytes"), size);
                        assert_eq!(num(r, "wire_bytes"), wire_bytes);
                        assert!(["rust_ns", "bulk_ns", "flex_ns"]
                            .iter()
                            .all(|key| num(r, key) > 0));
                        pairs.push((
                            ratio(r, "rust_ns", "flex_ns"),
                            ratio(r, "bulk_ns", "flex_ns"),
                        ));
                    }
                    assert_eq!(pairs.len(), 18);
                    let w = pairs.iter().filter(|(a, b)| *a > 1. && *b > 1.).count();
                    wins += w;
                    println!(
                        "{run} {file} {chunk} {spare} {:.3} {:.3} {w}",
                        median(pairs.iter().map(|x| x.0).collect()),
                        median(pairs.iter().map(|x| x.1).collect())
                    );
                }
            }
        }
    }
    println!("flex fastest {wins} of {}", data.len());
    Ok(())
}
