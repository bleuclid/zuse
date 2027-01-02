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
  [fill="#f7f8f9"]{fill:#1a2028}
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
    canvas(
        &format!(r#"viewBox="0 0 {w} {h}" width="{w}""#),
        h,
        title,
        motion,
    )
}
fn canvas(width: &str, h: u32, title: &str, motion: bool) -> String {
    static STYLE: OnceLock<String> = OnceLock::new();
    let style = STYLE.get_or_init(|| {
        TYPE.replace(
            "@FONT@",
            &STANDARD.encode(include_bytes!("../docs/art/RobotoMono.woff2")),
        )
    });
    let animation = if motion { MOTION } else { "" };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" {width} height="{h}" role="img"><title>{title}</title>{style}{THEME}{animation}"##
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
fn dither<const CELL: usize>(
    rect: [usize; 4],
    motion: bool,
    ink: &str,
    shade: impl Fn(f64, f64) -> f64,
) -> String {
    const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let [x, y, w, h] = rect;
    assert!(w % CELL == 0 && h % CELL == 0, "dither needs whole cells");
    // First-seen order keeps the rendered paths stable. Zero is solid.
    let mut groups: [String; 41] = std::array::from_fn(|_| String::new());
    let mut order = vec![];
    for j in 0..h / CELL {
        for i in 0..w / CELL {
            let u = (i * CELL) as f64 / w as f64;
            let v = (j * CELL) as f64 / h as f64;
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
            write!(
                groups[id],
                "M{} {}h{CELL}v{CELL}h-{CELL}Z",
                x + CELL * i,
                y + CELL * j
            )
            .unwrap();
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
        write!(
            s,
            r#"<path shape-rendering="crispEdges" fill="{ink}"{a} d="{}"/>"#,
            groups[id]
        )
        .unwrap();
    }
    s
}
// A solid paper layer keeps all four edges visible, even between animation frames.
fn panel(w: usize, h: usize) -> String {
    format!(r##"<rect width="{w}" height="{h}" fill="#f7f8f9"/>"##)
}
fn strip<const CELL: usize>(rect: [usize; 4], motion: bool, k: f64) -> String {
    panel(rect[2], rect[3])
        + &dither::<CELL>(rect, motion, "#292a2b", |x, y| {
            (0.11 + x * 0.92 + 0.12 * (9. * x + 3. * y + k).cos()).max(0.11)
        })
}
fn banners(motion: bool) -> Result<()> {
    let hero = include_str!("../docs/art/zuse.svg.in")
        .replace('\n', "")
        .replace(
            "@FACE@",
            &dither::<3>([0, 0, 297, 297], motion, "#090a09", |x, y| {
                1.17 - y * 0.8 - 0.3 * x + 0.15 * ((x + y) * 5.).sin()
            }),
        )
        .replace("@STRIP@", &strip::<3>([0, 0, 489, 54], motion, 1.));
    save(
        "zuse",
        open(1200, 428, "Zuse · Rust performance research", motion) + &hero,
        motion,
    )?;
    for (i, name) in ["Build", "Algorithms", "Crates", "Systems"]
        .iter()
        .enumerate()
    {
        let mut s = open(1041, 93, &format!("Zuse · {name}"), motion);
        // Keep the title on solid ink. Only the pixels beyond it shimmer.
        s += r##"<style>@media(prefers-color-scheme:dark){.paper{fill:#cdd4dc}}</style><rect class="paper" width="1041" height="93" fill="#f7f8f9"/><rect shape-rendering="crispEdges" width="219" height="93" fill="#090909"/>"##;
        s += &dither::<3>([216, 0, 825, 93], motion, "#090909", |x, y| {
            let phase = i as f64 * 1.57;
            let diagonal = x + 0.13 * (y - 0.5);
            1.07 - 0.96 * diagonal + 0.15 * (diagonal * 16. + phase).sin() * (4. * x * (1. - x))
        });
        s += &label(34, 55, name, 24, "#fff", 0.25);
        save(&name.to_lowercase(), s, motion)?;
    }
    // Render the breakpoints on their own grids instead of stretching square cells.
    let flow_panel = |width| {
        panel(width, 333)
            + &dither::<3>([0, 0, width, 333], motion, "#292a2b", |x, y| {
                (0.11 + 0.89 * x + 0.14 * (6. * y + 1.).cos() + 0.09 * (15. * x - 9. * y).sin())
                    .max(0.11)
            })
    };
    let flow = include_str!("../docs/art/workflow-tree.svg.in")
        .replace('\n', "")
        .replace("@STRIP@", &flow_panel(228))
        .replace("@MID@", &flow_panel(192))
        .replace("@SMALL@", &flow_panel(129));
    save(
        "workflow-tree",
        canvas(
            r#"width="100%""#,
            365,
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
    // The outer canvas has no viewBox so text stays at README body size.
    // Only the data layer scales horizontally. Keep its data coordinates
    // stable for the independent comparison against the recorded timings.
    let mut s = canvas(
        r#"width="100%""#,
        320,
        "Speedup over the original code, geometric mean across 61 tasks",
        true,
    );
    s += r#"<style>
    .narrow{display:none}
    .legend{transform:translateX(calc(100% - 164px))}
    .engine{transform:translateY(42px)}
    .flap{transform:translate(50px,-12px)}
    .plain{transform:translateY(134px)}
    @media(max-width:759px){
      .wide{display:none}
      .narrow{display:inline}
      .legend{transform:none;text-anchor:middle}
      .engine{transform:translate(25%,22px)}
      .engine .name{transform:translateX(-34px)}
      .flap{transform:translate(-6px,-12px)}
      .plain{transform:translate(73%,22px)}
    }
    @media(max-width:344px){.odd{display:none}}
    </style><symbol id="series" overflow="visible">"#;
    for v in 1..=max as usize {
        let top = format!("{}%", 100. * (max - v as f64) / (max - 1.));
        s += &label(-14, &top, format!("{v}×"), 16, GRAY, 0.)
            .replace("<text ", r#"<text text-anchor="end" dy="5" "#);
        write!(
            s,
            r##"<line x2="100%" y1="{top}" y2="{top}" stroke="#dedfe0"/>"##
        )?;
    }
    for k in 0..=10 {
        let class = if k % 2 == 1 { "odd" } else { "even" };
        s += &label(format!("{}%", k * 10), "100%", k, 16, GRAY, 0.).replace(
            "<text ",
            &format!(r#"<text class="{class}" text-anchor="middle" dy="31" "#),
        );
    }
    s += &label("50%", "100%", "Optimization round", 16, GRAY, 0.)
        .replace("<text ", r#"<text text-anchor="middle" dy="61" "#);
    s += r#"<svg viewBox="92 26 830 218" width="100%" height="100%" preserveAspectRatio="none" overflow="visible">"#;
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
    for (i, color, stroke, dash) in [(0, GRAY, 2, "stroke-dasharray=\"9 8\""), (1, INK, 3, "")] {
        write!(
            s,
            r#"<polyline points="{}" fill="none" stroke="{color}" stroke-width="{stroke}" vector-effect="non-scaling-stroke" stroke-linejoin="round" stroke-linecap="round" {dash}/>"#,
            points[i].join(" ")
        )?;
    }
    s += "</svg>";
    for (i, color) in [GRAY, INK].iter().enumerate() {
        for (k, r) in data.iter().enumerate() {
            let radius = if k == 10 { 4.5 } else { 3. };
            let fill = if i == 1 { *color } else { "#ffffff" };
            write!(
                s,
                r#"<circle cx="{}%" cy="{}%" r="{radius}" fill="{fill}" stroke="{color}" stroke-width="2"/>"#,
                k * 10,
                100. * (max - r[i]) / (max - 1.)
            )?;
        }
    }
    s += r##"</symbol>
    <use href="#series" class="wide" x="44" y="28" width="67%" height="214"/>
    <use href="#series" class="narrow" x="40" y="94" width="81%" height="158"/>
    <g class="legend">"##;
    for (i, class, name, color) in [
        (1, "engine", "Zuse", INK),
        (0, "plain", "Plain prompting", GRAY),
    ] {
        write!(s, r#"<g class="{class}">"#)?;
        s += &label(0, 0, name, 16, color, 0.).replace("<text ", "<text class=\"name\" ");
        if class == "engine" {
            s += r#"<g class="flap">"#;
            for (mode, width) in [("wide", 84), ("narrow", 62)] {
                write!(
                    s,
                    r#"<g class="{mode}" transform="translate({width} 0) scale(-1 1)">"#
                )?;
                s += &strip::<2>([0, 0, width, 14], true, 2.);
                s += "</g>";
            }
            s += "</g>";
        }
        s += &label(0, 29, format!("{:.3}×", data[10][i]), 16, color, 0.)
            .replace("<text ", "<text class=\"value\" ");
        s += "</g>";
    }
    s += "</g>";
    save("rounds", s, false)
}
pub fn run() -> Result<()> {
    banners(false)?;
    banners(true)?;
    curves()
}
