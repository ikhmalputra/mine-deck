//! The page shell: navigation, styles and the few lines of script that let
//! controls update results in place.

use maud::{html, Markup, PreEscaped, DOCTYPE};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Deck,
    Discovery,
    Data,
    Exploration,
    Processing,
    Operations,
    Engines,
}

const LINKS: [(Nav, &str, &str, &str); 7] = [
    (Nav::Deck, "/", "Deck", "◈"),
    (Nav::Discovery, "/discovery", "Discovery", "◎"),
    (Nav::Data, "/data", "Data", "▦"),
    (Nav::Exploration, "/exploration", "Exploration", "⟂"),
    (Nav::Processing, "/processing", "Processing", "⚙"),
    (Nav::Operations, "/operations", "Operations", "⛏"),
    (Nav::Engines, "/engines", "Engines", "✓"),
];

pub fn page(nav: Nav, title: &str, project: &str, demo: bool, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " · Mine Deck" }
                // An empty icon: no /favicon.ico request, no 404. The redesign picks the mark.
                link rel="icon" href="data:,";
                style { (PreEscaped(CSS)) }
            }
            body {
                header.top {
                    a.brand href="/" { span.logo { "◆" } "Mine Deck" }
                    nav {
                        @for (n, href, label, icon) in LINKS {
                            a href=(href) class=@if n == nav { "on" } { span.ic { (icon) } (label) }
                        }
                    }
                    div.proj { (project) }
                }
                @if demo {
                    div.demo {
                        b { "Sample district." } " Simulated ground with a hidden answer, so you can see the steps before you have data. Its gold and rare-earth clay are scored in " a href="/engines/district" { "How we know" } ". The mine returns are invented. "
                        form.inline method="post" action="/company" { input type="hidden" name="to" value="/"; button { "Back to your company" } }
                    }
                }
                main #main { (body) }
                script { (PreEscaped(JS)) }
            }
        }
    }
}

/// A labelled range slider that shows its value.
pub fn slider(
    name: &str,
    label: &str,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    unit: &str,
) -> Markup {
    html! {
        label.ctl {
            span.cl { (label) }
            input type="range" name=(name) min=(min) max=(max) step=(step) value=(value);
            output { (fmt_val(value, step)) } span.u { (unit) }
        }
    }
}

/// A labelled number box.
pub fn number(name: &str, label: &str, value: f64, step: f64, unit: &str) -> Markup {
    html! {
        label.ctl {
            span.cl { (label) }
            input type="number" name=(name) step=(step) value=(fmt_val(value, step));
            span.u { (unit) }
        }
    }
}

fn fmt_val(v: f64, step: f64) -> String {
    if step >= 1.0 {
        format!("{v:.0}")
    } else if step >= 0.1 {
        format!("{v:.1}")
    } else if step >= 0.01 {
        format!("{v:.2}")
    } else {
        format!("{v:.3}")
    }
}

/// A headline number.
pub fn stat(label: &str, value: &str, note: &str) -> Markup {
    html! {
        div.stat {
            div.sl { (label) }
            div.sv { (value) }
            @if !note.is_empty() { div.sn { (note) } }
        }
    }
}

/// The badge that says how far an engine's result can be trusted.
pub fn badge(kind: &str) -> Markup {
    let (class, text) = match kind {
        "ref" => ("b-ref", "reference-checked"),
        "rule" => ("b-rule", "rule check"),
        "screen" => ("b-screen", "screening"),
        "assume" => ("b-assume", "assumption"),
        _ => ("b-rule", kind),
    };
    html! { span class={"badge " (class)} { (text) } }
}

/// The instrument look (A): a headline over a main column and a side column.
pub fn split(crumb: &str, headline: Markup, main: Markup, side: Markup) -> Markup {
    html! {
        div.crumb { (crumb) }
        h1.big { (headline) }
        div.split { div.col { (main) } div.col { (side) } }
    }
}

/// A panel: a small label, something on its right, and the body.
pub fn panel(eyebrow: &str, aside: Markup, body: Markup) -> Markup {
    html! {
        section.pn {
            div.ph { span.eb { (eyebrow) } (aside) }
            (body)
        }
    }
}

/// How a rate reads: high is good, high is bad, or it should sit near the
/// fair line (a P10 to P90 range should hold the truth 80% of the time).
#[derive(Clone, Copy)]
pub enum Want {
    High,
    Low,
    Fair,
    Plain,
}

/// Rates as dots on a 0 to 100% line, each with its 95% interval. `v` is a
/// share `{k, n, lo, hi}` or a plain fraction.
pub fn rates(
    groups: &[(&str, Vec<(&str, &serde_json::Value, Want)>)],
    fair: Option<f64>,
) -> String {
    let (w, lw) = (860.0, 320.0);
    let x = |v: f64| lw + v / 100.0 * (w - lw - 190.0);
    let mut o = String::new();
    let mut y = 0.0;
    for (group, rows) in groups {
        o += &format!(
            r#"<text x="0" y="{:.0}" style="fill:#97a4b2;font:600 11px var(--mono);letter-spacing:.08em">{}</text>"#,
            y + 14.0,
            group.to_uppercase()
        );
        y += 30.0;
        for (name, v, want) in rows {
            let c = match want {
                Want::High => "#4fa59f",
                Want::Low => "#ff6b57",
                Want::Fair => "#74bdff",
                Want::Plain => "#66737f",
            };
            let (p, band, label) = match v.get("k") {
                Some(k) => {
                    let (k, n) = (
                        k.as_f64().unwrap_or(0.0),
                        v["n"].as_f64().unwrap_or(1.0).max(1.0),
                    );
                    let pc = |q: &str| v[q].as_f64().unwrap_or(0.0) * 100.0;
                    (
                        k / n * 100.0,
                        Some((pc("lo"), pc("hi"))),
                        format!("{:.0}% · {k} of {n}", k / n * 100.0),
                    )
                }
                None => {
                    let p = v.as_f64().unwrap_or(0.0) * 100.0;
                    (p, None, format!("{p:.0}%"))
                }
            };
            o += &format!(
                r#"<text x="0" y="{:.0}" style="fill:#e8eef4;font-size:13px">{name}</text><line x1="{:.1}" x2="{:.1}" y1="{:.0}" y2="{:.0}" style="stroke:#1f2833;stroke-width:2"/>"#,
                y + 12.0,
                x(0.0),
                x(100.0),
                y + 8.0,
                y + 8.0
            );
            if let Some((lo, hi)) = band {
                o += &format!(
                    r#"<line x1="{:.1}" x2="{:.1}" y1="{:.0}" y2="{:.0}" style="stroke:{c};stroke-width:10;opacity:.35"/>"#,
                    x(lo),
                    x(hi),
                    y + 8.0,
                    y + 8.0
                );
            }
            o += &format!(
                r#"<circle cx="{:.1}" cy="{:.0}" r="7" style="fill:{c}"/><text x="{:.1}" y="{:.0}" style="fill:#e8eef4;font:12px var(--mono)">{label}</text>"#,
                x(p),
                y + 8.0,
                x(100.0) + 16.0,
                y + 12.0
            );
            y += 40.0;
        }
        y += 12.0;
    }
    let mut head = String::new();
    if let Some(f) = fair {
        head = format!(
            r#"<line x1="{0:.1}" x2="{0:.1}" y1="0" y2="{1:.0}" style="stroke:#f2b54a;stroke-dasharray:3 4"/><text x="{2:.1}" y="{3:.0}" text-anchor="end" style="fill:#f2b54a;font-size:11px">a fair P10 to P90 range holds 80% →</text>"#,
            x(f),
            y,
            x(f) - 6.0,
            y + 14.0
        );
    }
    for v in [0.0, 100.0] {
        o += &format!(
            r#"<text x="{:.1}" y="{:.0}" text-anchor="middle" style="fill:#66737f;font-size:11px">{v:.0}%</text>"#,
            x(v),
            y + 14.0
        );
    }
    format!(
        r#"<svg viewBox="0 0 {w} {:.0}" role="img" aria-label="Rates with their 95% intervals">{head}{o}</svg>"#,
        y + 22.0
    )
}

/// The source line under a figure: where the numbers come from and how to replay them.
pub fn foot(text: &str) -> Markup {
    html! { div.ft { (text) } }
}

pub const CSS: &str = r#"
.stage{margin:6px 0 18px}
.stage .view{position:relative;height:76vh;min-height:520px;border-radius:14px;overflow:hidden;background:#07090d;box-shadow:0 1px 0 #ffffff0d inset,0 20px 60px -30px #000}
.stage canvas.gl{position:absolute;inset:0;width:100%;height:100%;display:block;cursor:grab;touch-action:none}
.stage canvas.gl:active{cursor:grabbing}
.stage .hud{position:absolute;inset:0;pointer-events:none;overflow:hidden;background:linear-gradient(180deg,#05070ab8 0,#05070a00 24%,#05070a00 74%,#05070a8c 100%)}
.stage .lbl{position:absolute;left:0;top:0;margin:-9px 0 0 -14px;font:600 10.5px/16px system-ui;color:#f3efe6;padding:0 6px;border-radius:8px;background:#0a0d12b8;white-space:nowrap;letter-spacing:.02em}
.stage .lbl.tgt{color:#1a1206;background:#e8b84ae6}.stage .lbl.tgt.hot{box-shadow:0 0 0 2px #fff6}
.stage .lbl.nxt{color:#05191d;background:#5ad1e6e0}
.stage .lbl.dim{color:#d7dbe0;background:#0a0d12a0;font-weight:500}
.stage .cap{position:absolute;left:22px;top:18px;max-width:46%;pointer-events:none;text-shadow:0 1px 12px #000c}
.stage .kick{font-size:10.5px;letter-spacing:.14em;text-transform:uppercase;color:#d9b25c;font-weight:600}
.stage .kick .badge{text-shadow:none;margin-left:6px;vertical-align:1px}
.stage .cap h2{font-size:24px;line-height:1.15;margin:4px 0 4px;font-weight:600;color:#fbf8f2;letter-spacing:-.01em}
.stage .cap .sub{margin:0;font-size:13px;color:#cfd4da;max-width:440px}
.stage .kpis{position:absolute;right:18px;top:18px;display:flex;gap:8px;pointer-events:none}
.kpi{background:#0a0d12a8;border:1px solid #ffffff14;border-radius:10px;padding:8px 12px;min-width:96px}
.kpi b{display:block;font-size:20px;font-weight:600;color:#fbf8f2;font-variant-numeric:tabular-nums;letter-spacing:-.01em}
.kpi span{display:block;font-size:10.5px;color:#aab1ba;letter-spacing:.04em;text-transform:uppercase}
.kpi.k-gold b{color:#f1c45a}.kpi.k-bad b{color:#ff7b70}.kpi.k-warn b{color:#f3b24f}.kpi.k-cyan b{color:#7fe0ef}
.stage .key{position:absolute;left:22px;bottom:80px;font-size:10.5px;color:#c4cad1;pointer-events:none;text-shadow:0 1px 6px #000}
.key .rampbar{width:200px;height:6px;border-radius:3px;margin:4px 0 2px}
.key .ends{display:flex;justify-content:space-between;width:200px;color:#9aa2ab}
.key .sw{display:inline-block;width:9px;height:9px;border-radius:2px;margin:0 4px 0 10px;vertical-align:-1px}.key .sw:first-child{margin-left:0}
.stage .tip{position:absolute;left:0;top:0;display:none;pointer-events:none;background:#0b0e14f0;border:1px solid #ffffff1f;border-radius:10px;padding:9px 11px;font-size:12px;line-height:1.45;color:#e6e9ed;max-width:290px;box-shadow:0 10px 30px -10px #000}
.stage .tip.on{display:block}.stage .tip b{color:#fff}
.stage .loading{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;gap:10px;color:#aab1ba;font-size:13px;background:#07090d;transition:opacity .8s}
.stage .loading span{width:14px;height:14px;border-radius:50%;border:2px solid #d9b25c;border-right-color:transparent;animation:spin 1s linear infinite}
.stage.ready .loading{opacity:0;pointer-events:none}
@keyframes spin{to{transform:rotate(1turn)}}
.stage .bar{position:absolute;left:14px;right:14px;bottom:14px;height:52px;display:flex;align-items:center;gap:12px;padding:0 10px 0 8px;background:#0a0d12c4;border:1px solid #ffffff14;border-radius:14px}
.stage .play{flex:none;width:36px;height:36px;border-radius:50%;border:0;background:#e8b84a;color:#17110a;cursor:pointer;display:grid;place-items:center;padding:0;font-size:13px}
.stage .play::before{content:'▶';margin-left:2px}.stage .play.on::before{content:'❚❚';margin-left:0;font-size:11px;letter-spacing:-1px}
.stage .play:hover{background:#f3c65b}
.stage .scrub{position:relative;flex:1;height:40px;min-width:120px}
.stage .spark{position:absolute;inset:2px 0 9px 0;opacity:.9}.stage .spark svg{display:block;width:100%;height:100%}
.stage .scrub input{position:absolute;left:0;right:0;bottom:0;width:100%;margin:0;height:14px;background:transparent;-webkit-appearance:none;appearance:none;cursor:pointer;border:0;outline:0;padding:0}
.stage .scrub input::-webkit-slider-runnable-track{height:3px;background:#ffffff26;border-radius:2px}
.stage .scrub input::-webkit-slider-thumb{-webkit-appearance:none;width:13px;height:13px;border-radius:50%;background:#fbf8f2;margin-top:-5px;box-shadow:0 0 0 3px #e8b84a55}
.stage .scrub input::-moz-range-track{height:3px;background:#ffffff26}.stage .scrub input::-moz-range-thumb{width:12px;height:12px;border-radius:50%;background:#fbf8f2;border:0}
.stage .tl{flex:none;min-width:96px;font-size:12px;color:#e6e9ed;font-variant-numeric:tabular-nums;text-align:right}
.stage .clock{flex:1;font-size:12.5px;color:#d7dbe0;font-variant-numeric:tabular-nums;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.stage .seg{display:flex;gap:2px;background:#ffffff0d;border-radius:9px;padding:2px;flex:none}
.stage .seg label{cursor:pointer}.stage .seg input{display:none}
.stage .seg span,.stage .seg .ev{display:block;padding:6px 11px;border-radius:7px;font-size:12px;color:#b9c0c8;background:none;border:0;cursor:pointer;white-space:nowrap}
.stage .seg input:checked+span{background:#ffffff1f;color:#fff}
.stage .seg .ev:hover,.stage .seg span:hover{color:#fff}
.stage .seg .ev.on{background:#ff5a4e2e;color:#ffb3ab}
.stage .adj{flex:none;background:#ffffff14;border:1px solid #ffffff1a;color:#e6e9ed;border-radius:9px;padding:7px 12px;font-size:12px;cursor:pointer}
.stage .adj:hover,.stage.drawn .adj{background:#ffffff26}
.stage .drawer{position:absolute;right:12px;top:12px;bottom:78px;width:330px;overflow:auto;background:#0c1017f2;border:1px solid #ffffff17;border-radius:14px;padding:12px 16px 14px;transform:translateX(calc(100% + 24px));transition:transform .35s cubic-bezier(.2,.8,.2,1);z-index:3}
.stage.drawn .drawer{transform:none}
.stage .drawer .dh{display:flex;justify-content:space-between;align-items:center;margin-bottom:4px}
.stage .drawer .x{background:none;border:0;color:#aab1ba;font-size:20px;cursor:pointer;line-height:1}
.stage .drawer h4{margin:14px 0 4px;font-size:10.5px;letter-spacing:.1em;text-transform:uppercase;color:#d9b25c}
.stage .drawer .keys{font-size:11px;color:#8d959e;margin:14px 0 0}
.stage .drawer button.restart{background:#ffffff14;border:1px solid #ffffff1a;color:#e6e9ed;border-radius:8px;padding:6px 10px;cursor:pointer;font-size:12px}
.pills{display:flex;flex-wrap:wrap;gap:5px;margin:4px 0}
.pills label{cursor:pointer}.pills input{display:none}
.pills span{display:block;padding:4px 9px;border-radius:12px;border:1px solid #ffffff1f;font-size:11.5px;color:#aab1ba}
.pills input:checked+span{background:#e8b84a24;border-color:#e8b84a88;color:#f6dfa4}
.stage.ov .view{height:calc(100vh - 196px);min-height:640px;border-radius:8px}
.stage.ov .left,.stage.ov .right{position:absolute;top:14px;bottom:80px;overflow:auto;background:#0b0f15e8;border:1px solid var(--line);border-radius:6px;padding:16px;display:flex;flex-direction:column;gap:10px;backdrop-filter:blur(6px)}
.stage.ov .left{left:14px;width:330px;bottom:auto;max-height:calc(100% - 94px)}
.stage.ov .right{right:14px;width:380px;bottom:auto;max-height:calc(100% - 94px)}
.stage.ov .cap,.stage.ov .kpis{position:static;max-width:none;text-shadow:none}
.stage.ov .kpis{flex-wrap:wrap;gap:18px}.stage.ov .kpi{background:none;border:0;padding:0;min-width:0}.stage.ov .kpi b{font:600 22px var(--mono)}.stage.ov .kpi span{text-transform:none;letter-spacing:0;font-size:11px}
.stage.ov .under{display:block;margin:0}
.stage.ov .story{font-size:12.5px;min-height:0;color:var(--muted)}
.stage.ov .chart canvas.trend{height:180px}
.stage.ov .bar{left:358px;right:408px}
.stage.ov .key{left:358px;bottom:80px}
.stage.ov[data-view=data] .qchart{display:none}
.stage .under{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:24px;margin:14px 4px 0;align-items:start}
.stage .story{margin:0;font-size:14px;line-height:1.6;color:#d5dae0;max-width:72ch;min-height:4.8em}
.stage .chart canvas.trend{width:100%;height:210px;display:block}
.tchart .tb{fill:#34404f}.tchart .tb.on{fill:#d9a640}
.tchart .tl,.qchart .tl{fill:#8d959e;font-size:10px}
.spark .sb{fill:#ffffff24}.spark .sb.on{fill:#e8b84a}.spark .sb.bad{fill:#ff5a4e}.spark .sb.warn{fill:#f0a83a}
@media(max-width:900px){.stage .view{height:68vh}.stage .cap{max-width:70%}.stage .kpis{top:auto;bottom:76px;right:12px}.kpi{min-width:0;padding:6px 9px}.kpi b{font-size:16px}.stage .under{grid-template-columns:1fr}.stage .drawer{left:12px;width:auto}.stage .key{display:none}.stage .seg span,.stage .seg .ev{padding:6px 8px}.stage .tl{display:none}}
.c3{display:grid;grid-template-columns:1fr auto auto;grid-template-areas:"l o u" "i i i";gap:0 4px;font-size:12px;margin:4px 0}
.c3 span{grid-area:l;color:var(--muted)}.c3 output{grid-area:o}.c3 i{grid-area:u;color:var(--muted);font-style:normal}
.c3 input{grid-area:i;width:100%;accent-color:var(--acc)}
.deep{margin:14px 0}.deep>summary{cursor:pointer;list-style:none;background:var(--panel);border:1px solid var(--line);border-radius:6px;padding:12px 16px;font-weight:600;color:var(--acc)}.deep>summary::before{content:'▸ ';}.deep[open]>summary::before{content:'▾ ';}.deep[open]>summary{margin-bottom:12px}
@font-face{font-family:"Inter";font-style:normal;font-weight:100 900;font-display:swap;src:url("/assets/fonts/InterVariable.woff2") format("woff2")}
@font-face{font-family:"JetBrains Mono";font-weight:400;font-display:swap;src:url("/assets/fonts/JetBrainsMono-Regular.woff2") format("woff2")}
@font-face{font-family:"JetBrains Mono";font-weight:600;font-display:swap;src:url("/assets/fonts/JetBrainsMono-SemiBold.woff2") format("woff2")}
:root{--bg:#0a0e14;--panel:#11161d;--panel2:#161d26;--line:#1f2833;--ink:#e8eef4;--muted:#97a4b2;--faint:#66737f;--acc:#f2b54a;--acc2:#74bdff;--bad:#ff6b57;--warn:#d9a13b;--ok:#4fa59f;--sans:"Inter",-apple-system,system-ui,"Segoe UI",sans-serif;--mono:"JetBrains Mono",ui-monospace,"SF Mono",Menlo,monospace}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--ink);font:14px/1.5 var(--sans);font-variant-numeric:tabular-nums;font-feature-settings:"cv11" 1,"ss01" 1;-webkit-font-smoothing:antialiased}
a{color:var(--acc)}
header.top{display:flex;align-items:center;gap:24px;height:48px;padding:0 20px;background:var(--bg);border-bottom:1px solid var(--line);position:sticky;top:0;z-index:5}
.brand{font-weight:650;font-size:14px;letter-spacing:.01em;color:var(--ink);text-decoration:none;display:flex;gap:8px;align-items:center}
.logo{color:var(--acc)}
header nav{display:flex;gap:4px;flex-wrap:wrap}
header nav{align-self:stretch}header nav a{color:var(--muted);text-decoration:none;padding:0 12px;display:flex;gap:6px;align-items:center;font-size:13px;font-weight:500;border-bottom:2px solid transparent}
header nav a:hover{color:var(--ink)}
header nav a.on{color:var(--ink);border-bottom-color:var(--acc)}
.ic{opacity:.6;font-size:12px}
.proj{margin-left:auto;color:var(--muted);font:12px var(--mono)}
.demo{background:#1c1609;color:#ecd59c;padding:7px 20px;font-size:13px;border-bottom:1px solid #3d3014}
.demo a{color:inherit}.demo form{display:inline}.demo button{background:none;border:1px solid #ecd59c66;border-radius:4px;color:#ecd59c;font:inherit;font-weight:600;padding:2px 10px;cursor:pointer}
main{padding:20px 24px 48px;max-width:1480px;margin:0 auto}
h1{font-size:22px;font-weight:650;letter-spacing:-.01em;margin:4px 0 4px}
h2{font-size:15px;font-weight:600;margin:0 0 10px;color:var(--ink)}
h3{font:600 11px var(--mono);margin:16px 0 8px;color:var(--faint);text-transform:uppercase;letter-spacing:.08em}
.lede{color:var(--muted);margin:0 0 16px;max-width:900px}
.journey{display:grid;gap:12px;max-width:900px}
.step .answer{font-size:17px;line-height:1.45;margin:10px 0}
.grid{display:grid;gap:14px}
.g2{grid-template-columns:minmax(0,1.5fr) minmax(0,1fr)}
.g2e{grid-template-columns:1fr 1fr}
.g3{grid-template-columns:repeat(3,minmax(0,1fr))}
.g4{grid-template-columns:repeat(4,minmax(0,1fr))}
.side{grid-template-columns:300px minmax(0,1fr)}
@media(max-width:1000px){.g2,.g2e,.g3,.g4,.side{grid-template-columns:1fr}}
.card{background:var(--panel);border:1px solid var(--line);border-radius:6px;padding:16px;min-width:0}
.card.tight{padding:10px 12px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px;margin-bottom:14px}
.stat{background:var(--panel);border:1px solid var(--line);border-radius:6px;padding:10px 14px}
.sl{color:var(--faint);font:11px var(--mono);text-transform:uppercase;letter-spacing:.06em}
.sv{font-size:22px;font-weight:600;margin-top:4px;letter-spacing:-.01em}
.sn{color:var(--muted);font-size:12px;margin-top:2px}
.ctl{display:grid;grid-template-columns:1fr 64px 34px;grid-template-areas:"l l l" "i o u";gap:2px 6px;margin:0 0 10px;align-items:center}
.ctl .cl{grid-area:l;color:var(--muted);font-size:12px}
.ctl input[type=range]{grid-area:i;width:100%;accent-color:var(--acc)}
.ctl output{grid-area:o;text-align:right;font-variant-numeric:tabular-nums}
.ctl input[type=number]{grid-column:1/3;grid-row:2;width:100%}
.ctl .u{grid-area:u;color:var(--muted);font-size:12px}
input,select,textarea,button{font:inherit;color:var(--ink);background:var(--panel2);border:1px solid var(--line);border-radius:4px;padding:5px 8px}
textarea{width:100%;font-family:var(--mono);font-size:12px}
button,.btn{background:var(--acc);color:#1a1204;border:1px solid var(--acc);font-weight:600;cursor:pointer;padding:6px 12px;border-radius:4px;text-decoration:none;display:inline-block;font-size:13px}
button.sec,.btn.sec{background:transparent;color:var(--ink);border:1px solid var(--line)}
button:hover,.btn:hover{filter:brightness(1.1)}
.row{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
.row>label{display:flex;flex-direction:column;gap:2px;color:var(--muted);font-size:12px}
table.t{width:100%;border-collapse:collapse;font-size:13px}
table.t th{position:sticky;top:0;background:var(--panel);text-align:left;color:var(--faint);font:600 11px var(--mono);text-transform:uppercase;letter-spacing:.05em;padding:6px 8px;border-bottom:1px solid var(--line);white-space:nowrap}
table.t td{padding:5px 8px;border-bottom:1px solid var(--line);white-space:nowrap}
table.t td.n,table.t th.n{text-align:right}
table.t td.wrap{white-space:normal;min-width:220px}
table.t tr:hover td{background:var(--panel2)}
.scroll{overflow:auto;max-height:560px;border:1px solid var(--line);border-radius:6px}
.muted{color:var(--muted)}
.small{font-size:12px}
svg{display:block;width:100%;height:auto}
svg text{fill:var(--muted);font-size:11px;font-family:inherit}
.cap{width:100%;max-width:420px;display:block}.cap text{font-size:9px}
svg .frame{fill:none;stroke:var(--line)}
svg .tick{stroke:var(--line)}
svg .al{fill:var(--muted);font-size:11.5px}
svg .bar{fill:var(--acc2)}
svg .marker{stroke:var(--acc);stroke-dasharray:4 3;stroke-width:1.5}
svg .ml{fill:var(--acc);font-size:11px;font-weight:600}
svg .zero{stroke:#55627a;stroke-dasharray:3 3}
svg .dot{fill:var(--acc2);fill-opacity:.55}
svg.map{background:#070a0f;border-radius:6px;cursor:crosshair}
.legend{display:flex;gap:10px;flex-wrap:wrap;align-items:center;color:var(--muted);font-size:12px;margin:6px 0}
.legend i{display:inline-block;width:11px;height:11px;border-radius:2px;margin-right:4px;vertical-align:-1px}
.legend .bar{display:inline-block;width:160px;height:10px;border-radius:3px}
.badge{display:inline-block;font:600 10px/16px var(--mono);padding:0 6px;border-radius:3px;vertical-align:1px;margin-left:6px;letter-spacing:.04em;text-transform:uppercase}
.b-ref{background:#173a28;color:#8fe0ab}
.b-rule{background:#16324a;color:#8cc4f0}
.b-screen{background:#3b2f14;color:#f0cf7d}
.b-assume{background:#3d1f2a;color:#f0a3b6}
.pill{display:inline-block;padding:0 7px;border-radius:3px;font:600 11px/18px var(--mono);letter-spacing:.02em}
.pass{background:#173a28;color:#8fe0ab}.warn{background:#3b2f14;color:#f0cf7d}.fail{background:#43201c;color:#f3a296}
.centres{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}
@media(max-width:900px){.centres{grid-template-columns:1fr}}
a.centre{display:block;text-decoration:none;color:var(--ink);background:var(--panel);border:1px solid var(--line);border-radius:6px;padding:16px 18px;transition:border-color .15s}
a.centre:hover{border-color:var(--acc)}
.centre .ct{font-size:16px;font-weight:600;display:flex;gap:10px;align-items:center}
.centre .ct span{color:var(--acc);font-size:20px}
.centre p{color:var(--muted);margin:6px 0 10px}
.centre .kp{display:flex;gap:18px;flex-wrap:wrap}
.centre .kp div{font-size:12px;color:var(--muted)}
.centre .kp b{display:block;font-size:16px;font-weight:600;color:var(--ink)}
.chain{display:flex;gap:6px;flex-wrap:wrap;margin:8px 0 18px}
.chain span{background:var(--panel);border:1px solid var(--line);border-radius:4px;padding:3px 10px;font-size:12px;color:var(--muted)}
.chain span.hit{border-color:var(--acc);color:var(--ink)}
.tabs{display:flex;gap:2px;flex-wrap:wrap;margin-bottom:16px;border-bottom:1px solid var(--line)}
.tabs a{padding:8px 12px;color:var(--muted);text-decoration:none;font-size:13px;font-weight:500;border-bottom:2px solid transparent;margin-bottom:-1px}
.tabs a:hover{color:var(--ink)}.tabs a.on{color:var(--ink);border-bottom-color:var(--acc)}
.note{border-left:2px solid var(--acc);background:var(--panel2);padding:8px 12px;border-radius:0 4px 4px 0;color:var(--ink);font-size:13px;margin:10px 0}
.flash{background:#10241f;color:#a9e0cf;border:1px solid #1d4038;padding:8px 12px;border-radius:4px;margin-bottom:12px}
.flash.err{background:#2a1512;color:#ffc2b8;border-color:#4d241e}
details summary{cursor:pointer;color:var(--muted)}
code{background:var(--panel2);padding:1px 5px;border-radius:3px;font:12px var(--mono)}
label.pick input,label.thumb input{position:absolute;opacity:0;pointer-events:none}
label.pick span{display:inline-block;padding:5px 12px;border-radius:4px;background:var(--panel2);border:1px solid var(--line);color:var(--muted);cursor:pointer;font-size:13px}
label.pick input:checked+span{color:#1b1405;background:var(--acc);border-color:var(--acc);font-weight:600}
label.thumb{cursor:pointer;display:block;border:2px solid transparent;border-radius:8px;padding:2px}
label.thumb:has(input:checked){border-color:var(--acc)}
body.busy .out{opacity:.7;transition:opacity .2s}
.hash{font-family:var(--mono);font-size:11px;color:var(--muted)}
.crumb{font-size:12px;color:var(--muted);margin-top:4px}
h1.big{font-size:26px;font-weight:600;letter-spacing:-.015em;margin:4px 0 16px;max-width:1100px}
.split{display:grid;grid-template-columns:minmax(0,1fr) 420px;gap:16px;align-items:start}
.split .col{display:flex;flex-direction:column;gap:16px;min-width:0}
.pn{background:var(--panel);border:1px solid var(--line);border-radius:6px;padding:16px;display:flex;flex-direction:column;gap:10px;min-width:0}
.pn p{margin:0}.pn table.t{margin:0}
.ph{display:flex;justify-content:space-between;align-items:center;gap:8px}
.eb{font:600 11px var(--mono);text-transform:uppercase;letter-spacing:.08em;color:var(--faint)}
.ft{font:11px var(--mono);color:var(--faint);border-top:1px solid var(--line);padding-top:8px}
.ok{color:var(--ok)}.bad{color:var(--bad)}.acc{color:var(--acc)}
.kv{display:flex;justify-content:space-between;gap:12px;font-size:12px;padding:4px 0;border-top:1px solid var(--line)}.kv span:first-child{color:var(--muted)}.kv span:last-child{font-family:var(--mono);text-align:right}
.kv.long{display:grid;grid-template-columns:150px minmax(0,1fr);gap:16px}.kv.long span:first-child{font:12px var(--mono)}.kv.long span:last-child{font-family:var(--sans);text-align:left;color:var(--ink)}.warn{color:var(--warn)}.mute{color:var(--faint)}.mono{font-family:var(--mono)}
.vstrip{display:flex;gap:4px;margin:4px 0 14px}.chip{flex:1;text-align:center;font:600 11px var(--mono);padding:7px 0;border-radius:3px;color:#0a0e14;text-decoration:none}
.chip.ok{background:var(--ok)}.chip.bad{background:var(--bad)}.chip.warn{background:var(--warn)}.chip.mute{background:#3a4655;color:var(--ink)}
.vd{display:inline-block;font:600 11px var(--mono);border:1px solid currentColor;border-radius:3px;padding:2px 8px;white-space:nowrap}
.tests a,.pn .kv a{color:var(--ink);text-decoration:none}.tests a:hover,.pn .kv a:hover{color:var(--acc);text-decoration:underline}
.tests td{white-space:normal;vertical-align:middle;padding:10px 8px}.tests td:last-child{font-size:13px}
.centres{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:4px 22px}.centres h3{margin:12px 0 6px}
.eng{display:grid;grid-template-columns:40px minmax(0,1fr) auto;gap:8px;align-items:baseline;font-size:12.5px;padding:3px 0;border-bottom:1px solid var(--line)}
.squares{display:grid;grid-template-columns:repeat(auto-fill,14px);gap:4px;margin:4px 0 12px}.sq{width:14px;height:14px;border-radius:2px}.sq.ok{background:var(--ok)}.sq.bad{background:var(--bad)}
.stack{display:flex;height:12px;border-radius:2px;overflow:hidden;gap:2px;margin:4px 0 10px}
.legend{display:flex;flex-wrap:wrap;gap:6px 16px;font-size:12.5px;margin-bottom:8px}.legend i{display:inline-block;width:10px;height:10px;border-radius:2px;margin-right:6px}
.acc2{color:var(--acc2)}
.ops3{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px;align-items:start}.ops3 .pn{margin:0}.ops3 h2.q{font-size:13px;color:var(--muted);font-weight:500;margin:0 0 6px}.ops3 .answer{font-size:17px;line-height:1.35;font-weight:600;margin:0 0 12px}.ops3 table.t{font-size:12.5px}
.links4{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:16px;margin-top:16px}.links4 a{display:block;padding:14px 16px;background:var(--panel);border:1px solid var(--line);border-radius:6px;color:var(--ink);text-decoration:none}.links4 a:hover{border-color:var(--acc)}.links4 b{display:block;margin-bottom:4px}.links4 span{font-size:12.5px;color:var(--muted)}
.lotpath{display:grid;grid-auto-flow:column;grid-auto-columns:minmax(150px,1fr);gap:8px;overflow-x:auto;margin:6px 0 12px}.lotpath .link{border:1px solid var(--line);border-radius:4px;padding:10px;display:flex;flex-direction:column;gap:4px;font-size:12.5px}.lotpath .link.weak{border-color:var(--bad);background:#ff6b5712}
.lotpath .bar{height:48px;display:flex;align-items:flex-end;margin:4px 0}.lotpath .bar i{display:block;width:100%;background:var(--acc);opacity:.85;border-radius:1px}.lotpath .q{font-size:15px}
.home{display:grid;grid-template-columns:330px minmax(0,1fr) 380px;gap:16px;align-items:start;margin-top:4px}
.home>.pn,.home>.col{max-height:calc(100vh - 190px);overflow:auto}
.hmap .inset{position:absolute;top:0;aspect-ratio:196/134;border:1px solid var(--line);border-radius:4px;background:rgba(10,14,20,.55)}
.hmap{position:relative;aspect-ratio:300/224;max-height:calc(100vh - 190px);margin:0 auto;width:100%}
.hmap canvas,.hmap svg{position:absolute;inset:0;width:100%;height:100%;object-fit:contain}
.hmap canvas{filter:blur(1.2px) saturate(1.1)}
.goal{display:flex;flex-direction:column;gap:8px;background:var(--panel);border:1px solid var(--line);border-radius:6px;padding:14px 16px;color:var(--ink);text-decoration:none}
.goal:hover{border-color:#2c3a48}
.trust3{display:inline-flex;gap:3px}.trust3 i{width:14px;height:4px;border-radius:1px}
.ramp{height:8px;border-radius:2px;background:linear-gradient(90deg,#2a3340 0 45%,#5c2a52 70%,#b23a48 82%,#e2702e 90%,#f2b54a 96%,#ffe58a)}
.links{display:flex;gap:6px;flex-wrap:wrap}.links a{font-size:12px;padding:5px 10px;border:1px solid var(--line);border-radius:4px;color:var(--ink);text-decoration:none}.links a:hover{border-color:var(--acc);color:var(--acc)}
.strip{display:grid;grid-template-columns:repeat(5,1fr);margin:16px 0 28px;background:var(--panel);border:1px solid var(--line);border-radius:6px}
.strip a{display:flex;align-items:center;gap:10px;padding:14px 18px;color:var(--muted);text-decoration:none;border-left:1px solid var(--line)}.strip a:first-child{border-left:0}
.strip a .t{flex:1;font-size:14px}.strip a.on,.strip a:hover{color:var(--ink)}
.strip .n{width:24px;height:24px;border-radius:50%;border:1px solid var(--faint);display:grid;place-items:center;font:600 11px var(--mono)}
.strip a.on .n{background:var(--acc2);border-color:var(--acc2);color:#0a0e14}
.w3{display:grid;grid-template-columns:290px minmax(0,1fr) 350px;gap:16px;align-items:start;margin-top:8px}
.w3 .tabs a{padding:6px 8px;font-size:12px}
.inputs2{display:grid;grid-template-columns:1fr 1fr;gap:10px}
.pn label{display:flex;flex-direction:column;gap:4px}.pn input[type=text],.pn input[type=number]{width:100%}
.callout{margin:0;padding:2px 0 2px 12px;border-left:3px solid var(--acc);font-size:13px}
.vd.acc{color:var(--acc)}
.nums{display:flex;align-items:baseline;gap:6px}.nums b{font:600 26px var(--mono)}.nums span{font-size:11px;color:var(--muted);margin-right:12px}
.pn.plan{border-style:dashed;background:none}
.two{display:grid;grid-template-columns:1fr 1fr;gap:16px;margin-top:16px}.two>section{margin:0}
.inputs4{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:14px;align-items:start}.inputs4>.card{margin:0!important}
.split .col+.col .kv.long{grid-template-columns:92px minmax(0,1fr);gap:10px}
"#;

const JS: &str = r#"
(function(){
  function show(e){var o=e.target.nextElementSibling;if(e.target.type==='range'&&o&&o.tagName==='OUTPUT'&&!o.id){o.value=e.target.value;}}
  async function go(f){
    var q=new URLSearchParams(new FormData(f)).toString();
    var url=(f.getAttribute('action')||location.pathname).split('?')[0]+'?'+q;
    document.body.classList.add('busy');
    try{
      var r=await fetch(url);var html=await r.text();
      var doc=new DOMParser().parseFromString(html,'text/html');
      document.querySelectorAll('.out[id]').forEach(function(el){var n=doc.getElementById(el.id);if(n){el.replaceWith(n);}});
      history.replaceState(null,'',url);
    }finally{document.body.classList.remove('busy');}
  }
  function live(e){show(e);var f=e.target.closest('form.live');if(!f)return;clearTimeout(f._t);f._t=setTimeout(function(){go(f)},160);}
  document.addEventListener('input',live);
  document.addEventListener('change',function(e){var f=e.target.closest('form.live');if(f&&e.target.type!=='range'){clearTimeout(f._t);go(f);}});
})();
"#;

#[cfg(test)]
mod tests {
    /// Every page names its own icon, so the browser does not ask for a
    /// /favicon.ico the server does not have and log a 404 on every page.
    #[test]
    fn every_page_names_its_icon() {
        let h = super::page(super::Nav::Engines, "T", "x", false, maud::html! {}).into_string();
        assert!(h.contains(r#"<link rel="icon" href="data:,">"#), "{h:.400}");
    }

    #[test]
    fn a_slider_sentence_is_not_overwritten_by_its_number() {
        // An output with an id holds a sentence that its screen's own script writes.
        assert!(super::JS.contains("o.tagName==='OUTPUT'&&!o.id"));
    }
}
