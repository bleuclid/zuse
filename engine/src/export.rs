//! Explicitly export a trusted local comparison catalog. Never write over an existing snapshot.
use super::*;
pub fn run(binary: &str, dest: &Path) -> Result<V> {
    let root = PathBuf::from(env::var_os("ZUSE_HOME").ok_or("set ZUSE_HOME")?).join("catalog");
    let cwd = env::current_dir()?;
    let argv = [binary.to_string()];
    let call = |name: &str, args| catalog::local(&argv, &cwd, 20, name, args);
    let header = Regex::new(r"(?m)^[\w.-]+@[\w.+-]+ [\w./+-]+\.rs:\d+[^\n]*\n  [^\n]+\n?")?;
    let valid = Regex::new("^[a-z0-9-]+$")?;
    let mut rows = json!({});
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let op = path
            .file_stem()
            .and_then(|x| x.to_str())
            .ok_or("invalid catalog path")?;
        if !valid.is_match(op) {
            return Err("invalid operation ID".into());
        }
        let meta = read(&path)?;
        let hits = call(
            "search_functions",
            json!({"query":op.replace('-', " "),"limit":8}),
        )?;
        rows[op] = json!({"title":meta["title"].as_str().ok_or("missing title")?,"aliases":meta.get("aliases").cloned().unwrap_or(json!([])),
 "alternatives":call("find_faster_alternatives",json!({"operation":op,"limit":4}))?,
 "benchmarks":call("get_benchmarks",json!({"operation":op}))?,
 "functions":header.find_iter(&hits).map(|m|m.as_str()).collect::<String>()});
    }
    let n = rows.as_object().unwrap().len();
    if n == 0 {
        return Err("empty catalog".into());
    }
    fs::File::create_new(dest)?.write_all(&serde_json::to_vec(&rows)?)?;
    Ok(json!({"operations":n}))
}
