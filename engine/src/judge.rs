//! Run deterministic CLI workloads on two already isolated, trusted builds.
use super::*;
use std::{
    io::Read,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
pub(crate) fn measure(dir: &Path, args: &[String], timeout: Duration) -> Result<(Vec<u8>, u64)> {
    let mut cmd = Command::new(args.first().ok_or("empty workload")?);
    cmd.args(&args[1..]).current_dir(dir);
    measure_command(&mut cmd, timeout)
}
pub(crate) fn measure_command(cmd: &mut Command, timeout: Duration) -> Result<(Vec<u8>, u64)> {
    let start = Instant::now();
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).spawn()?;
    let mut stream = child.stdout.take().unwrap().take(1048577);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = vec![];
        let r = stream.read_to_end(&mut bytes).map(|_| bytes);
        let _ = tx.send(r);
    });
    let data = match rx.recv_timeout(timeout) {
        Ok(Ok(b)) if b.len() <= 1048576 => b,
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("timeout, output exceeded 1 MiB or read failed".into());
        }
    };
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err("timeout".into());
        }
        std::thread::yield_now();
    };
    let ns = start.elapsed().as_nanos() as u64;
    if !status.success() || data.iter().all(u8::is_ascii_whitespace) {
        return Err("failed workload or empty output".into());
    }
    Ok((data, ns))
}
pub(crate) fn score(pairs: &[[u64; 2]], planned: usize) -> V {
    let mut ratios: Vec<_> = pairs.iter().map(|[a, b]| *a as f64 / *b as f64).collect();
    ratios.sort_by(f64::total_cmp);
    let n = ratios.len();
    let median = (ratios[(n - 1) / 2] + ratios[n / 2]) / 2.;
    let wins = ratios.iter().filter(|x| **x > 1.).count();
    json!({"pairs_ns":pairs,"wins":wins,"median_speedup":median,"passed":n==planned&&median>=1.03&&wins*4>=3*n,"stopped_early":n<planned,"planned_pairs":planned})
}
pub(crate) fn compare(
    base: &Path,
    new: &Path,
    args: &[String],
    count: usize,
    timeout: Duration,
    early: bool,
) -> Result<V> {
    let (reference, _) = measure(base, args, timeout)?;
    let check = |dir: &Path| -> Result<u64> {
        let (h, ns) = measure(dir, args, timeout)?;
        if h != reference {
            return Err("output mismatch".into());
        }
        Ok(ns)
    };
    check(new)?;
    let mut pairs = vec![];
    let mut losses = 0;
    for i in 0..count {
        let (a, b) = if i % 2 == 0 {
            (check(base)?, check(new)?)
        } else {
            let b = check(new)?;
            (check(base)?, b)
        };
        pairs.push([a, b]);
        losses += usize::from(a <= b);
        if early && i % 2 == 1 && 4 * losses > count {
            break;
        }
    }
    let mut result = score(&pairs, count);
    use sha2::{Digest, Sha256};
    result["digest"] = json!(format!("{:x}", Sha256::digest(&reference)));
    result["stdout_bytes"] = json!(reference.len());
    Ok(result)
}
pub fn run(cfg: &V, base: &Path, new: &Path, out: &Path) -> Result<V> {
    let base = base.canonicalize()?;
    let new = new.canonicalize()?;
    if base == new {
        return Err("use separate builds".into());
    }
    let count = cfg
        .get("pairs")
        .unwrap_or(&json!(10))
        .as_u64()
        .ok_or("invalid pairs")? as usize;
    let secs = cfg
        .get("timeout")
        .unwrap_or(&json!(120))
        .as_u64()
        .ok_or("invalid timeout")?;
    if !(6..=100).contains(&count) || !count.is_multiple_of(2) || !(1..=86400).contains(&secs) {
        return Err("expected 6–100 even pairs and a 1–86400 second timeout".into());
    }
    let mut commands = Vec::new();
    for name in ["train", "validation", "final"] {
        let args: Vec<String> = serde_json::from_value(cfg[name].clone())?;
        if args.is_empty() || args.iter().any(|s| s.trim().is_empty()) || commands.contains(&args) {
            return Err("use distinct, nonempty workload commands".into());
        }
        commands.push(args);
    }
    fs::create_dir(out)?;
    let mut report = json!({"passed":false,"baseline":base,"candidate":new,"config":cfg});
    for (name, args) in ["train", "validation", "final"].into_iter().zip(commands) {
        let early = name != "final" && cfg["fast_reject"] == true;
        let result = compare(&base, &new, &args, count, Duration::from_secs(secs), early);
        let error = result.as_ref().err().map(|e| e.to_string());
        report[name] = result.unwrap_or_else(|_| json!({"passed":false,"error":error}));
        let passed = report[name]["passed"] == true;
        if name == "final" {
            report["passed"] = json!(passed);
        }
        fs::write(out.join("report.tmp"), serde_json::to_vec_pretty(&report)?)?;
        fs::rename(out.join("report.tmp"), out.join("report.json"))?;
        if let Some(msg) = error {
            return Err(msg.into());
        }
        if !passed {
            break;
        }
    }
    Ok(report)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gates() {
        assert_eq!(score(&[[103, 100]; 10], 10)["passed"], true);
        assert_eq!(score(&[[102, 100]; 10], 10)["passed"], false);
        assert_eq!(score(&[[130, 100]; 6], 10)["passed"], false);
        let mut p = [[120, 100]; 10];
        p[..3].fill([100, 100]);
        assert_eq!(score(&p, 10)["passed"], false);
    }
}

#[cfg(all(test, unix))]
mod process_tests {
    use super::*;
    #[test]
    fn rejects_wrong_output() {
        let args = ["/bin/pwd".to_string()];
        let result = compare(
            Path::new("/"),
            Path::new("/tmp"),
            &args,
            6,
            Duration::from_secs(3),
            false,
        );
        assert!(result.unwrap_err().to_string().contains("output mismatch"));
    }
    #[test]
    fn fails_closed() {
        let t = Duration::from_secs(3);
        let root = Path::new("/");
        assert!(measure(root, &["/usr/bin/false".into()], t).is_err());
        assert!(measure(root, &["/bin/echo".into()], t).is_err());
        assert!(measure(
            root,
            &["/bin/sleep".into(), "1".into()],
            Duration::from_millis(30)
        )
        .is_err());
    }
}
