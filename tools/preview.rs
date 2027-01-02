//! Render the local component index. Only the inline Markdown used in module
//! descriptions is supported. All links resolve within the repository.
use super::*;
use std::fmt::Write;
const REPO: &str = "https://github.com/bleuclid/zuse";
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
fn links(mut text: &str, module: Option<&str>) -> Result<String> {
    let mut out = String::new();
    while let Some((before, rest)) = text.split_once('[') {
        let Some((label, tail)) = rest.split_once("](") else {
            break;
        };
        let Some((path, after)) = tail.split_once(')') else {
            break;
        };
        out.push_str(before);
        if let Some(name) = module {
            let root = std::env::current_dir()?;
            let (target, fragment) = path.split_at(path.find('#').unwrap_or(path.len()));
            let p = root
                .join("zuse-research")
                .join(name)
                .join(target)
                .canonicalize()?;
            let rel = p.strip_prefix(root)?.to_str().ok_or("invalid link")?;
            write!(
                out,
                r#"<a href="{REPO}/blob/main/{}{}">{label}</a>"#,
                escape(rel),
                escape(fragment)
            )?;
        } else {
            out.push_str(label)
        }
        text = after;
    }
    out.push_str(text);
    Ok(out)
}
fn md(text: &str, key: &str) -> Result<String> {
    let mut out = String::new();
    for (i, part) in escape(text).split('`').enumerate() {
        if i % 2 == 1 {
            write!(out, "<code>{part}</code>")?
        } else {
            out.push_str(part)
        }
    }
    links(&out, Some(key))
}
pub fn html() -> Result<String> {
    let meta = std::process::Command::new("cargo")
        .args([
            "metadata",
            "--locked",
            "--offline",
            "--format-version",
            "1",
            "--no-deps",
        ])
        .output()?;
    if !meta.status.success() {
        return Err("cargo metadata failed".into());
    }
    let packages: serde_json::Value = serde_json::from_slice(&meta.stdout)?;
    let version = packages["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "zuse")
        .and_then(|p| p["version"].as_str())
        .ok_or("missing package")?;
    let readme = fs::read_to_string("README.md")?;
    let benchmark = readme
        .lines()
        .find_map(|line| {
            line.split_once(" [See the method and timings](docs/benchmarks/zuse-engine/)")
        })
        .ok_or("missing README benchmark summary")?
        .0;
    let mut parts = benchmark.split("**");
    let mut summary = escape(parts.next().unwrap_or_default());
    while let Some(bold) = parts.next() {
        let tail = parts
            .next()
            .ok_or("unbalanced emphasis in benchmark summary")?;
        write!(summary, "<strong>{}</strong>{}", escape(bold), escape(tail))?;
    }
    let mut blocks = readme
        .split("```text\n")
        .skip(1)
        .filter_map(|s| s.split_once("\n```").map(|x| x.0));
    let prompt = blocks
        .find(|block| block.contains("/OPTIMIZE.md"))
        .ok_or("missing instruction")?;
    let research = fs::read_to_string("zuse-research/README.md")?;
    let footer = research
        .split_once("```text\n")
        .and_then(|(_, s)| s.split_once("\n```"))
        .ok_or("missing research footer")?
        .0;
    type Module = (usize, String, String, String, String, String);
    let modules: Vec<Module> = serde_json::from_str(&fs::read_to_string("tools/modules.json")?)?;
    let mut measurements: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in research.lines().filter(|l| l.starts_with("| [")) {
        let parts: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [key, origin, result, base, guidance] = parts.as_slice() else {
            return Err("invalid component".into());
        };
        let name = key[1..].split_once("](").ok_or("invalid module")?.0;
        let result = escape(&links(result, None)?.replace("**", ""));
        measurements.entry(name.into()).or_default().push(format!(r#"<b>{result}</b><small>{} · Baseline — {}</small><span><strong class="guidance">When to use it</strong> {}</span>"#,escape(origin),escape(base),escape(guidance)));
    }
    let cats = ["Build", "Algorithms", "Crates", "Systems"];
    let mut sections = String::from("<nav id=\"modules\">");
    for cat in cats {
        write!(sections, "<a href=\"#{}\">{cat}</a>", cat.to_lowercase())?
    }
    sections.push_str("</nav>");
    for (i, cat) in cats.iter().enumerate() {
        let slug = cat.to_lowercase();
        write!(
            sections,
            "<section id=\"{slug}\">{}",
            fs::read_to_string(format!("docs/art/{slug}.svg"))?
        )?;
        for (_, key, display, kind, lead, body) in modules.iter().filter(|m| m.0 == i + 1) {
            let values = measurements
                .get(key)
                .ok_or("missing component")?
                .join("<br><br>");
            let (display, lead, body, kind) = (
                escape(display),
                md(lead, key)?,
                md(body, key)?,
                escape(kind),
            );
            let key = escape(key);
            write!(
                sections,
                r#"<details><summary><strong>{key}</strong><div class="measure">{values}</div><span class="tag">{kind}</span></summary><div class="content"><strong>{display}</strong><p>{lead}</p><p>{body}</p><a href="{REPO}/tree/main/zuse-research/{key}">View {key} on GitHub ↗</a></div></details>"#
            )?;
        }
        sections.push_str("</section>");
    }
    Ok(TEMPLATE
        .replace("PACKAGE_VERSION", &escape(version))
        .replace("REPO", REPO)
        .replace("MODULE_COUNT", &modules.len().to_string())
        .replace("{{TITLE}}", &fs::read_to_string("docs/art/zuse.svg")?)
        .replace("{{BENCHMARK}}", &summary)
        .replace("{{INSTRUCTION}}", &escape(prompt))
        .replace("{{MODULES}}", &sections)
        .replace("{{FOOTER}}", &escape(footer)))
}

const TEMPLATE: &str = r###"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Zuse · Rust performance research</title>
<style>
*{box-sizing:border-box}html{color-scheme:dark;scroll-behavior:smooth}body{background:#111213;color:#e9e9e8;font:16px/1.56 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;margin:0}
main{max-width:1190px;margin:auto;padding:0 4vw 70px}header,.links,nav,.row{display:flex;align-items:center;justify-content:space-between;gap:20px}header{height:70px;border-bottom:1px solid #393a3b}header,button,nav,.tag,small,.row{font:12px/1.5 ui-monospace,Menlo,monospace;letter-spacing:1px;text-transform:uppercase}button,summary{cursor:pointer}a{color:inherit;text-decoration:none}a:hover{color:white;text-decoration:underline}header span,small,.tag{color:#afafaf}svg{width:100%;height:auto;display:block}a.button,button{border:1px solid #5a5a5a;padding:9px 15px;background:transparent;color:#eee}button:hover,a.button:hover{background:#e4e4e3;color:#111;text-decoration:none}.row{margin:30px 0 12px}.prompt{font:14px/1.67 ui-monospace,Menlo,monospace;display:block;overflow-wrap:anywhere;border:1px solid #555;padding:18px 20px;background:#191a1b;color:#f4f4f4;border-left:3px solid #eee}h1{font-size:clamp(26px,4.3vw,53px);line-height:1.12;font-weight:550;letter-spacing:-.045em;margin:25px 0 15px}p{color:#bcbdbf;margin:10px 0 18px;max-width:74ch}.grid{display:grid;grid-template-columns:repeat(4,1fr);gap:1px;background:#383838;border:1px solid #383838;margin-top:38px}.grid div{background:#151617;padding:21px 18px}.grid b{display:block;font-size:clamp(24px,3.4vw,38px);letter-spacing:-1px;font-weight:500}nav{margin:45px 0 30px;justify-content:start;flex-wrap:wrap}nav a{border-bottom:1px solid #999;padding:6px 0}section{margin-top:32px;scroll-margin-top:22px}section svg{border:1px solid #434343}details{border-bottom:1px solid #373839}summary{display:grid;grid-template-columns:25% 45% 1fr 20px;align-items:center;min-height:67px;padding:10px}summary:after{content:'+';color:#aaa;font:20px monospace}details[open] summary:after{content:'−'}summary:hover{background:#1d1e1f}summary::-webkit-details-marker{display:none}summary strong{font:600 18px ui-monospace,Menlo,monospace;color:white}summary span{color:#c7c7c6}.content{padding:0 15px 22px 25.8%}.content a{text-decoration:underline;color:#eee}.content p{overflow-wrap:anywhere}footer{margin:50px 0 0;white-space:pre;color:#bbb;font:12px/1.3 monospace}code{color:#fff}::selection{background:#ddd;color:#111}
@media(max-width:730px){.links>a:first-child,summary .tag{display:none}.grid{grid-template-columns:1fr 1fr}.grid div{padding:14px}.grid small{font-size:10px}summary{grid-template-columns:32% 1fr 18px;font-size:14px}summary strong{font-size:15px}.content{padding-left:10px}nav{gap:15px}.prompt{font-size:12px}button{white-space:nowrap;padding:8px 11px}.row{font-size:10px;gap:10px}summary strong{font-size:14px}.row a{letter-spacing:0}header{font-size:10px}main{padding-top:8px}header{height:55px}footer{font-size:8px}}
summary{grid-template-columns:22% 47% 1fr 20px;gap:8px}summary strong{overflow-wrap:anywhere}.measure{padding:10px 0}.measure b{display:block;font-size:21px;letter-spacing:-.03em}.measure span{font-size:14px;display:block}.measure small{display:block;letter-spacing:0;text-transform:none;margin:4px 0;font-size:12px}.content{padding-left:23%}
@media(max-width:730px){summary{grid-template-columns:1fr 20px;padding:14px 6px;gap:0}summary strong{font-size:17px}summary:after{grid-row:1;grid-column:2}.measure{grid-row:2;grid-column:1/3;padding-bottom:0}.content{padding-left:6px}}
summary .measure .guidance{font:600 12px/1.5 ui-monospace,monospace;letter-spacing:.04em;text-transform:uppercase;margin-right:4px;color:#eee}
</style><main><header><div>▨　 ZUSE <span>　/　PACKAGE_VERSION</span></div><div class="links"><a href="#modules">MODULE_COUNT modules</a><a class="button" href="REPO">GitHub ↗</a></div></header>{{TITLE}}<h1>Rust optimizations by workload</h1><p>{{BENCHMARK}}</p><p><a href="https://github.com/bleuclid/zuse/tree/main/mcp#connect-an-mcp-client">Connect Zuse once</a> for crate search. After the run, you can <a href="REPO/blob/main/docs/FEEDBACK.md">contribute to Zuse Research</a> by sharing code changes and benchmark results from each cycle.</p><p><a href="https://github.com/bleuclid/zuse/blob/main/docs/USAGE.md">Quick start</a> · <a href="https://github.com/bleuclid/zuse/blob/main/docs/ROUTER.md">Crate Map</a> · <a href="https://github.com/bleuclid/zuse/tree/main/docs/benchmarks/zuse-engine">Benchmarks</a></p>
<div class="row"><span>1. <a href="REPO/tree/main/mcp#connect-an-mcp-client">Connect Zuse MCP</a>　2. Paste the prompt</span><button id="copy">Copy ↗</button></div><div class="prompt" id="instruction">{{INSTRUCTION}}</div>
{{MODULES}}<footer>{{FOOTER}}</footer></main><script>
const btn=document.querySelector('#copy'),promptText=document.querySelector('#instruction');
btn.onclick=async()=>{try{await navigator.clipboard.writeText(promptText.textContent);btn.textContent='Copied ✓'}catch{const r=document.createRange();r.selectNodeContents(promptText);const s=getSelection();s.removeAllRanges();s.addRange(r);btn.textContent='Selected'}setTimeout(()=>btn.textContent='Copy ↗',1800)}
</script></html>
"###;
