//! Verify paired crossover order, output identity and routing decisions.
use super::*;

fn traces(name: &str, rows: &Rows, out: &mut String) -> Result<()> {
    assert_eq!(rows[2][0]["sha256"], rows[3][0]["sha256"]);
    assert_eq!(rows[2][0]["sha256"], rows[5][0]["sha256"]);
    let mut counts = Vec::<(&str, usize)>::new();
    let mut totals = Vec::new();
    for round in &rows[3] {
        let mut total = 0u64;
        for trace in round["trace"].as_array().ok_or("missing traces")? {
            let mut fields = trace.as_str().ok_or("bad trace")?.split_whitespace();
            let key = fields.next().ok_or("missing decision")?;
            if let Some((_, n)) = counts.iter_mut().find(|(k, _)| *k == key) {
                *n += 1;
            } else {
                counts.push((key, 1));
            }
            total += fields.next().ok_or("missing setup time")?.parse::<u64>()?;
        }
        totals.push(total as f64);
    }
    let decisions = counts
        .iter()
        .map(|(key, n)| format!("'{key}': {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    writeln!(
        out,
        "{name} {{{decisions}}} {:.3} ms median setup",
        median(totals) / 1e6
    )?;
    Ok(())
}

pub fn read(root: &Path, name: &str, routed: bool, out: &mut String) -> Result<Rows> {
    let arms = if routed { ROUTED } else { SELECTED };
    let previous = fs::read_to_string(format!("docs/samples/refresh-initial/ec2/{name}.jsonl"))?;
    let reference = previous
        .lines()
        .map(serde_json::from_str::<Value>)
        .find(|v| routed || v.as_ref().is_ok_and(|r| r["arm"] == "stock"))
        .ok_or("no reference")??;
    assert!(reference["checksum"].is_string());
    let mut rows: Rows = Default::default();
    let data = fs::read_to_string(root.join(format!("ec2/{name}.jsonl")))?;
    assert_eq!(data.lines().count(), 72);
    let mut order = [[false; 6]; 12];
    let mut slots = [[0; 6]; 6];
    for line in data.lines() {
        let r: Value = serde_json::from_str(line)?;
        assert_eq!(r["workload"], name);
        assert_eq!(r["checksum"], reference["checksum"]);
        for metric in ["cycles", "wall_s"] {
            assert!(r[metric].as_f64().is_some_and(|v| v > 0.));
        }
        if name == "webapp" {
            assert_eq!(r["requests"], 2000);
        }
        let i = r["round"].as_u64().ok_or("missing round")? as usize;
        let a = arms
            .iter()
            .position(|&arm| r["arm"] == arm)
            .ok_or("unknown arm")?;
        let slot = r["slot"].as_u64().ok_or("missing slot")? as usize;
        assert!(i < 12 && slot < 6 && rows[a][i].is_null() && !order[i][slot]);
        order[i][slot] = true;
        slots[a][slot] += 1;
        if routed && a != 3 {
            assert!(r["trace"].as_array().is_some_and(Vec::is_empty));
        }
        rows[a][i] = r;
    }
    assert_eq!(slots, [[2; 6]; 6]);
    for arm in &rows {
        assert!(
            arm[0]["sha256"].is_string() && arm.iter().all(|v| v["sha256"] == arm[0]["sha256"])
        );
    }
    if routed {
        traces(name, &rows, out)?
    } else {
        assert_eq!(rows[0][0]["sha256"], reference["sha256"]);
    }
    Ok(rows)
}
