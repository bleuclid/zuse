//! Render the README, including static and animated versions of each Bayer field.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    fmt::{Display, Write},
    sync::OnceLock,
};
const INK: &str = "#101112";
const GRAY: &str = "#595b5e";
const TYPE: &str = r##"<style>@font-face{font-family:RobotoMono;src:url(data:font/woff2;base64,@FONT@) format("woff2");font-weight:100 700}text{font-weight:400}.value{font-weight:520}</style>"##;
// Keep the canvas transparent. Only the foreground and the internal faces
// of the stacked Z and chart markers need a dark-scheme palette.
const THEME: &str = r##"<style>
@media (prefers-color-scheme:dark){
  [fill="#090a09"],[fill="#0c0c0e"],[fill="#101112"]{fill:#f0f3f6}
  [fill="#292a2b"],[fill="#333333"]{fill:#d1d7de}
  [fill="#595b5e"],[fill="#555555"]{fill:#adb6c0}
  [fill="#f7f7f7"]{fill:#171b21}
  [fill="#efefef"]{fill:#21262d}
  [fill="#ffffff"]{fill:#0d1117}
  [fill="#c4c6c8"]{fill:#58616b}
  [stroke="#101112"],[stroke="#111111"]{stroke:#f0f3f6}
  [stroke="#595b5e"],[stroke="#555555"],[stroke="#6e6d6c"]{stroke:#adb6c0}
  [stroke="#dedfe0"]{stroke:#373e47}
}
</style>"##;
const MOTION: &str = r##"<style>
@keyframes zuse-dim{0%,100%{opacity:1}10%{opacity:.2}15%{opacity:.52}21%{opacity:.32}36%{opacity:1}62%{opacity:.8}}
@keyframes zuse-glint{0%,100%{opacity:0}26%{opacity:.18}43%{opacity:.94}48%{opacity:.54}54%{opacity:.82}70%{opacity:0}}
@media (prefers-reduced-motion:no-preference){
  .zuse-dim{animation:zuse-dim 3.2s linear infinite}
  .zuse-glint{animation:zuse-glint 3.2s linear infinite}
}
</style>"##;
fn open(w: u32, h: u32, title: &str, motion: bool) -> String {
    static STYLE: OnceLock<String> = OnceLock::new();
    let style = STYLE.get_or_init(|| {
        TYPE.replace(
            "@FONT@",
            &STANDARD.encode(include_bytes!("../docs/art/RobotoMono.woff2")),
        )
    });
    let animation = if motion { MOTION } else { "" };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img"><title>{title}</title>{style}{THEME}{animation}"##
    )
}
fn save(name: &str, svg: String, motion: bool) -> Result<()> {
    let suffix = if motion { "-motion" } else { "" };
    fs::write(format!("docs/art/{name}{suffix}.svg"), svg + "</svg>")?;
    Ok(())
}
fn label(
    x: impl Display,
    y: impl Display,
    t: impl Display,
    size: u32,
    color: &str,
    spacing: f64,
) -> String {
    format!(
        r#"<text x="{x}" y="{y}" font-family="RobotoMono, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace" fill="{color}" font-size="{size}" letter-spacing="{spacing}">{t}</text>"#
    )
}
fn dither(rect: [usize; 4], motion: bool, ink: &str, shade: impl Fn(f64, f64) -> f64) -> String {
    const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let [x, y, w, h] = rect;
    // First-seen order keeps the rendered paths stable. Zero is solid.
    let mut groups: [String; 41] = std::array::from_fn(|_| String::new());
    let mut order = vec![];
    for j in 0..h.div_ceil(3) {
        for i in 0..w.div_ceil(3) {
            let u = (i * 3) as f64 / w as f64;
            let v = (j * 3) as f64 / h as f64;
            let value = shade(u, v);
            let delta = value - (BAYER[(j % 4) * 4 + i % 4] as f64 + 0.5) / 16.;
            let active = motion && value > 0.03 && value < 0.97 && delta.abs() < 0.16;
            if delta <= 0. && !active {
                continue;
            }
            let noise = ((i * 73 + j * 421 + i * j * 31) % 101) as f64 / 101.;
            let phase = (24. * u + 6. * v + 3. * noise) as usize % 20;
            let id = if active {
                1 + phase + 20 * usize::from(delta <= 0.)
            } else {
                0
            };
            if groups[id].is_empty() {
                order.push(id)
            }
            write!(groups[id], "M{} {}h3v3h-3Z", x + 3 * i, y + 3 * j).unwrap();
        }
    }
    let mut s = String::new();
    for id in order {
        let mut a = String::new();
        if id > 0 {
            let (kind, alpha) = if id <= 20 { ("dim", 1) } else { ("glint", 0) };
            let delay = 3.2 * (((id - 1) % 20) as f64 / 20. - 1.);
            a = format!(
                r#" class="zuse-{kind}" opacity="{alpha}" style="animation-delay:{delay:.2}s""#
            )
        }
        write!(s, r#"<path fill="{ink}"{a} d="{}"/>"#, groups[id]).unwrap();
    }
    s
}
fn strip(rect: [usize; 4], motion: bool, k: f64) -> String {
    dither(rect, motion, "#292a2b", |x, y| {
        x * 0.95 + 0.15 * (9. * x + 3. * y + k).cos()
    })
}
fn banners(motion: bool) -> Result<()> {
    let hero = include_str!("../docs/art/zuse.svg.in")
        .replace('\n', "")
        .replace(
            "@FACE@",
            &dither([0, 0, 297, 297], motion, "#090a09", |x, y| {
                1.17 - y * 0.8 - 0.3 * x + 0.15 * ((x + y) * 5.).sin()
            }),
        )
        .replace("@STRIP@", &strip([0, 0, 489, 54], motion, 1.));
    save(
        "zuse",
        open(1200, 428, "Zuse · Rust performance toolkit", motion) + &hero,
        motion,
    )?;
    for (i, name) in ["Build", "Algorithms", "Crates", "Systems"]
        .iter()
        .enumerate()
    {
        let mut s = open(1040, 91, &format!("Zuse · {name}"), motion);
        s += &label(34, 54, name, 24, INK, 0.25);
        s += &strip([528, 19, 490, 54], motion, (i + 1) as f64);
        save(&name.to_lowercase(), s, motion)?;
    }
    let flow = include_str!("../docs/art/workflow-tree.svg.in")
        .replace('\n', "")
        .replace(
            "@STRIP@",
            &dither([735, 27, 438, 342], motion, "#292a2b", |x, y| {
                1.66 * x - 0.68 + 0.19 * (6. * y + 1.).cos() + 0.09 * (15. * x - 9. * y).sin()
            }),
        );
    save(
        "workflow-tree",
        open(
            1200,
            396,
            "Zuse Engine · From profile to verified build",
            motion,
        ) + &flow,
        motion,
    )
}
fn curves() -> Result<()> {
    let data = rounds::curves()?;
    let x = |k: usize| 92 + 83 * k;
    let max = (data.iter().flatten().copied().fold(0., f64::max) * 2. + 0.15).ceil() / 2.;
    let y = |v: f64| 244. - 218. * (v - 1.) / (max - 1.);
    let mut s = open(
        1200,
        326,
        "Speedup over the original code, geometric mean across 61 tasks",
        false,
    );
    for v in 1..=max as usize {
        let top = y(v as f64);
        s += &label(26, top + 8., format!("{v}×"), 23, GRAY, 0.);
        write!(s, r##"<path d="M92 {top} L922 {top}" stroke="#dedfe0"/>"##)?;
    }
    for k in 0..=10 {
        s += &label(x(k), 279, k, 22, GRAY, 0.).replace("<text ", "<text text-anchor=\"middle\" ");
    }
    s += &label(x(5), 316, "Optimization round", 22, GRAY, 0.)
        .replace("<text ", "<text text-anchor=\"middle\" ");
    let points = [0, 1].map(|i| {
        data.iter()
            .enumerate()
            .map(|(k, r)| format!("{},{}", x(k), y(r[i])))
            .collect::<Vec<_>>()
    });
    let gap = points[0]
        .iter()
        .chain(points[1].iter().rev())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    write!(
        s,
        r##"<defs><pattern id="dots" width="7" height="7" patternUnits="userSpaceOnUse"><circle cx="3.5" cy="3.5" r="1" fill="#c4c6c8"/></pattern></defs><polygon points="{gap}" fill="url(#dots)"/>"##
    )?;
    for (i, name, color, stroke, dash) in [
        (0, "Plain prompting", GRAY, 3, "stroke-dasharray=\"9 8\""),
        (1, "Zuse Engine", INK, 4, ""),
    ] {
        write!(
            s,
            r#"<polyline points="{}" fill="none" stroke="{color}" stroke-width="{stroke}" stroke-linejoin="round" stroke-linecap="round" {dash}/>"#,
            points[i].join(" ")
        )?;
        for (k, r) in data.iter().enumerate() {
            let radius = if k == 10 { 6. } else { 3.5 };
            let fill = if i == 1 { color } else { "#ffffff" };
            write!(
                s,
                r#"<circle cx="{}" cy="{}" r="{radius}" fill="{fill}" stroke="{color}" stroke-width="2.5"/>"#,
                x(k),
                y(r[i])
            )?;
        }
        let end = data[10][i];
        let h = y(end) + if i == 1 { -7. } else { 14. };
        s += &label(953, h - 8., name, 24, color, -0.35);
        s += &label(953, h + 28., format!("{end:.3}×"), 32, color, -1.)
            .replace("<text ", "<text class=\"value\" ");
    }
    save("rounds", s, false)
}
pub fn run() -> Result<()> {
    banners(false)?;
    banners(true)?;
    curves()
}
