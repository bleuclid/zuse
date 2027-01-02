//! Zuse Research leads from local source signals.
use super::*;
pub const INSTRUCTION:&str="Check research_candidates against the workload semantics. For each relevant candidate benchmark an isolated direct call from the local Zuse checkout or record a concrete incompatibility in notes. Include API and feature. Compare against the current code, including conversions and allocations. Prior results do not prove local gains. Keep the dependency only with verified use and repeatable gains.";
const APIS:&[(&str,&str,&str,&str)]=&[
("integer-sort","\\bsort(?:_unstable)?(?:_by(?:_key)?|_by_cached_key)?\\s*\\(","","zuse::sort::by_u64(&mut rows, |r| r.key) stable ascending u64. For compact Copy rows try zuse::sort::copy_by_u64 instead. Preserve tie order and signed keys. Scratch allocation may lose on small, ordered or duplicate-heavy inputs."),
("page","\\b(?:truncate|take|select_nth_unstable\\w*|top_k)\\s*\\(","","zuse::sort::page_by(&rows, offset, limit, |a,b| a.cmp(b)) returns stable Vec<usize> indices. Only if the rest need not be sorted. O(n) scratch. 6.22x vs Rust full sort_by_key in a separate random-key page test."),
("ranks","percentile|median|quantile|select_nth|\\bp(?:50|95|99)\\b","","zuse::stats::nth_many_u32(&values, &ranks) returns Vec<u32> in request order, zero-based valid usize ranks only. Prior three-rank test 1.119–1.144x vs Rust selection. Single ranks may lose."),
("decimal","\\b(?:write|writeln|format)!|\\.to_string\\(|\\b(?:itoa|push_u\\d+|push_num|write_uint)\\b","","zuse::itoa::push(&mut out, value) appends a primitive integer to String with plain decimal Display semantics. No padding, width or hex. zuse::itoa::Buffer::new().format(value) borrows the buffer. Distinct from upstream itoa."),
("parse","\\.parse\\b|parse_(?:u\\d+|amount|decimal)|ascii_digit","ztext","zuse::ztext::parse_fixed::<0>(bytes) -> Option<u64>, unsigned ASCII only. SCALE=2 requires exactly two decimals. Preserve signs, whitespace, overflow and errors."),
("sum","HashMap|\\.entry\\(","zmap","zuse::zmap::sum_by_key(iter) accepts (&str,u64) items, returns Option<HashMap<String,u64>> with checked addition. Requires unordered string totals."),
("count","HashMap|\\.entry\\(","zsystem","zuse::zsystem::increment(&mut counts,key) for HashMap<String,u32> and &str returns Option<u32>, checked increment. Best on repeated keys."),
("buffer","Vec::with_capacity|Vec::<u8>|write_all|Vec<u8>","zsystem","zuse::zsystem::ResponseBuffer::new(cap).write(|out| ...) fills a reusable Vec<u8>, returning a borrowed slice. Keep buffer across requests. Skip if owned output required."),
("lines","read_line|BufRead|\\.lines\\(","zio","zuse::zio::ByteLines::new(reader, max_bytes).visit(|line| Ok(())) for BufRead, bounded byte lines. Verify terminators and errors."),
("typed-json","serde_json|\\.json\\b","zjson-parse","zuse::zjson_parse::from_slice::<T>(bytes) for typed records. Different error type. Check semantics and numeric regressions."),
("substring","\\.find\\(|\\.contains\\(|memmem","","zuse::find::Finder::new(needle).find(hay) on &str returns Option<usize>. Reuse finder across many haystacks. Wraps upstream memchr, report separately."),
];
#[cfg(test)]
#[path = "test_research_candidates.rs"]
mod tests;
pub fn candidates(root: &Path, hotspot: &V, files: Option<&[String]>) -> Result<V> {
    let root = root.canonicalize()?;
    let mut paths = vec![];
    if let Some(files) = files {
        paths.extend(files.iter().map(PathBuf::from));
    } else {
        // Zuse declares a custom library path in its root Cargo manifest.
        let src = if !root.join("src").exists()
            && root
                .join("zuse-research")
                .symlink_metadata()
                .is_ok_and(|m| m.is_dir())
        {
            root.join("zuse-research/src")
        } else {
            root.join("src")
        };
        if src.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            scan::list(&root, &src, &mut paths)?;
            paths.sort();
        }
    }
    let hot = hotspot["location"]
        .as_str()
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default();
    paths.sort_by_key(|p| p != Path::new(hot));
    let mut result = vec![];
    let mut found = BTreeSet::new();
    let patterns = APIS
        .iter()
        .map(|(_, re, _, _)| regex::Regex::new(re))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for file in paths {
        if file
            .components()
            .any(|v| !matches!(v, std::path::Component::Normal(_)))
            || matches!(
                file.file_name().and_then(|x| x.to_str()),
                Some("tests.rs" | "generator.rs")
            )
        {
            continue;
        }
        let path = root.join(&file);
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) || path.canonicalize()? != path {
            continue;
        }
        use std::io::Read;
        let mut b = vec![];
        fs::File::open(path)?.take(1200000).read_to_end(&mut b)?;
        let code: String = String::from_utf8_lossy(&b).chars().take(300000).collect();
        for (&(id, _, feature, api), re) in APIS.iter().zip(&patterns) {
            if found.contains(id) {
                continue;
            }
            if let Some(m) = re.find(&code) {
                found.insert(id);
                let n = 1 + code.as_bytes()[..m.start()]
                    .iter()
                    .filter(|&&b| b == b'\n')
                    .count();
                result.push(json!({"id":id,"feature":feature,"api":api,"location":format!("{}:{n}",file.display())}));
            }
        }
    }
    Ok(V::Array(result))
}
