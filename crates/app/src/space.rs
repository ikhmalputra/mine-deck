//! The spatial screen of the Discovery and Exploration centres: the answer and
//! the numbered tools on the left, one 3-D scene on the right, and the proof
//! below. `space.js` draws; every figure on it comes from Rust.

use maud::{html, Markup, PreEscaped};

pub struct Space<'a> {
    /// The scene `space.js` builds: `malaysia`, `tenement`, `deposit` or `holes`.
    pub view: &'a str,
    /// Where the numbers come from: `real`, `demo` or `yours`, and its words.
    pub source: (&'a str, &'a str),
    /// The answer and the tools.
    pub panel: Markup,
    pub key: Markup,
    pub chart: Markup,
}

pub fn space(s: Space) -> Markup {
    html! {
        style { (PreEscaped(LIGHT)) (PreEscaped(CSS)) }
        div.space data-view=(s.view) {
            aside.panel { (s.panel) }
            div.world {
                canvas #gl tabindex="0" aria-label=(if s.view == "malaysia" { "Map. Arrow keys move it, plus and minus zoom." } else { "3-D view. Arrow keys turn it, plus and minus zoom." }) {}
                svg #over aria-hidden="true" {}
                div #pins {}
                div #tip hidden {}
                span class={"src " (s.source.0)} { (s.source.1) }
                div.how {
                    b { @if s.view == "deposit" { "Drag ✥ to move the hole" } @else if s.view == "holes" { "Click a hole to read it" } @else { "Click any spot to ask why" } }
                    @if s.view == "malaysia" { " · drag to move · scroll to zoom" }
                    @else { " · drag to turn · scroll to zoom · right-drag to move" }
                }
                div #card hidden aria-live="polite" {}
                div.wkey { (s.key) }
                div.wchart { (s.chart) }
            }
        }
        script src="/assets/space.js" defer {}
    }
}

/// One tool: its number, what it is for, what happens when you use it.
pub fn tool(n: u8, title: &str, help: &str, body: Markup) -> Markup {
    html! {
        div.tool {
            span.n { (n) }
            h2 { (title) }
            p { (help) }
            div.do { (body) }
        }
    }
}

/// How far to trust the headline, in the journey's words.
pub fn trust(level: &str, reason: &str) -> Markup {
    html! { p class={"trust " (level)} { b { "Trust: " (level) ". " } (reason) } }
}

/// A coloured legend: a title and (colour, label) rows.
pub fn key(title: &str, rows: &[(&str, &str)]) -> Markup {
    html! {
        b { (title) }
        @for (colour, label) in rows { div { i style={"background:" (colour)} {} (label) } }
    }
}

/// The light look: the colours, the header and the trust box.
pub const LIGHT: &str = r#"
:root{--bg:#fff;--panel:#fff;--panel2:#f1f5fd;--line:#dde4f0;--ink:#10203a;--muted:#566583;--acc:#1757ff;--acc2:#0f8f86}
header.top{background:#fff}
.trust{margin:12px 0 0;padding:10px 12px;border-radius:10px;background:#ffeae6;color:#8f1d0b;font-size:13.5px}
.trust.fair,.trust.screening{background:#fff3d1;color:#6b4a00}.trust.good{background:#d9f7e8;color:#066a41}
"#;

const CSS: &str = r#"
main{padding:0;max-width:none}
.space{display:grid;grid-template-columns:392px minmax(0,1fr);height:calc(100vh - 54px);min-height:600px;border-bottom:1px solid var(--line)}
.space .panel{position:relative;overflow:auto;padding:20px 22px 28px;border-right:1px solid var(--line);background:#fff}
.space h1{font-size:25px;line-height:1.2;letter-spacing:-.02em;margin:10px 0 8px}
.space .ans{font-size:15.5px;margin:0}
.space a{color:var(--acc)}
.places{display:flex;gap:6px;flex-wrap:wrap}
.places a{padding:7px 14px;border-radius:99px;background:var(--panel2);color:var(--muted)!important;text-decoration:none;font-weight:600;font-size:13px}
.places a.on{background:var(--ink);color:#fff!important}
.tool{margin-top:18px;padding-top:16px;border-top:1px solid var(--line);display:grid;grid-template-columns:28px minmax(0,1fr);column-gap:12px}
.tool .n{width:28px;height:28px;border-radius:50%;background:var(--acc);color:#fff;font-weight:700;display:grid;place-items:center}
.tool h2{font-size:16px;line-height:28px;margin:0}
.tool p{grid-column:2;color:var(--muted);font-size:13.5px;margin:0}
.tool .do{grid-column:2;margin-top:8px;min-width:0}
.tool input[type=range]{width:100%;accent-color:var(--acc)}
.tool output{font-weight:600;font-size:14px}
.chips{display:flex;flex-wrap:wrap;gap:6px}
.chips label{cursor:pointer}
.chips input{position:absolute;opacity:0}
.chips span,.chips button,.chips a{display:block;border:1px solid var(--line);background:#fff;color:var(--ink)!important;border-radius:99px;padding:5px 12px;font:600 13px/1.4 inherit;text-decoration:none;cursor:pointer}
.chips input:checked+span,.chips button.on{background:var(--acc);border-color:var(--acc);color:#fff!important}
.chips input:focus-visible+span{outline:2px solid var(--ink)}
.world{position:relative;min-width:0;overflow:hidden;background:linear-gradient(180deg,#e8f1ff,#f9fbff 70%)}
[data-view=malaysia] .world{background:linear-gradient(180deg,#a9d2f7,#cfe6fb)}
[data-view=deposit] .world,[data-view=holes] .world{background:radial-gradient(120% 100% at 50% 35%,#23357f,#0a1130 75%)}
.world canvas{position:absolute;inset:0;width:100%;height:100%;cursor:grab;touch-action:none}
.world canvas:active{cursor:grabbing}
#pins .pin{position:absolute;left:0;top:0;font-weight:700;font-size:12px;line-height:1;white-space:nowrap;padding:5px 9px;border-radius:8px;border:0;box-shadow:0 4px 14px -4px #10203a66;pointer-events:none}
#pins button.pin{pointer-events:auto;cursor:pointer}
#tip{position:absolute;left:0;top:0;pointer-events:none;background:#fff;border:1px solid var(--line);border-radius:10px;padding:9px 11px;font-size:12.5px;line-height:1.45;max-width:280px;box-shadow:0 10px 30px -10px #10203a66;z-index:3}
.src{position:absolute;left:16px;top:14px;font-weight:700;font-size:12.5px;padding:6px 12px;border-radius:99px;background:#ffe8a3;color:#6b4a00}
.src.real{background:#d9f7e8;color:#066a41}.src.yours{background:#dbe6ff;color:#0b3aa8}.src.synthetic{background:#ece4ff;color:#4b2a9e}
.how{position:absolute;right:16px;top:14px;font-size:12.5px;color:#566583;background:#ffffffd9;padding:6px 12px;border-radius:99px;pointer-events:none}
.wkey,.wchart{position:absolute;bottom:16px;background:#fffffff2;border:1px solid var(--line);border-radius:12px;padding:11px 14px;font-size:12.5px}
.wkey{left:16px;pointer-events:none}.wchart{right:16px;width:340px}
.wkey:empty,.wchart:empty{display:none}
.wkey b,.wchart b{display:block;margin-bottom:4px;font-size:13px}
.wkey i{display:inline-block;width:12px;height:12px;border-radius:3px;margin-right:7px;vertical-align:-2px;box-shadow:inset 0 0 0 1px #0000002e}
.wchart svg{width:100%;display:block}
.tool .ctl{margin-bottom:6px}
.space .locator{width:100%;display:block;border:1px solid var(--line);border-radius:12px}
.space .locator text{font-size:22px;fill:#10203a;paint-order:stroke;stroke:#fff;stroke-width:5px}
[data-view=holes] .wkey b{margin-top:6px}
[data-view=holes] .wchart{width:460px;display:none}[data-view=holes] .wchart.on{display:block}
[data-view=holes] .wchart text{font-size:13px;fill:#33415c}
.tool .do>input[type=range]{width:100%}
.tool .row{font-size:13px;color:var(--ink)}
.tool .do>input[type=range]{margin-top:6px}
button.bar{display:grid;grid-template-columns:30px 1fr 40px;gap:8px;align-items:center;width:100%;background:none;color:var(--ink);padding:2px 0;font-weight:600;font-size:12px;text-align:left}
button.bar i{display:block;height:9px;border-radius:5px;background:var(--panel2)}
button.bar em{display:block;height:9px;border-radius:5px;background:#e8283f}button.bar em.done{background:#10203a}
[data-view=tenement] .wchart{width:270px}
[data-view=deposit] .wchart{width:270px}
[data-view=deposit] button.bar em{background:#c3d2f5}[data-view=deposit] button.bar em.on{background:var(--acc)}
.tool .fields{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;margin-bottom:8px;font-size:12px;color:var(--muted)}
.tool .fields input{width:100%}
.tool details{margin-top:8px;font-size:13px}.tool summary{cursor:pointer;color:var(--acc);font-weight:600}
.tool h3{font-size:13.5px;margin:6px 0 2px}.tool .do p.small{margin:2px 0}
.how b{color:var(--ink)}
#over{position:absolute;inset:0;width:100%;height:100%;pointer-events:none;overflow:hidden}
#over path{vector-effect:non-scaling-stroke;stroke-linejoin:round}
#over .abroad{fill:#e7eaf1;stroke:#aeb8ca;stroke-width:.8}
#over .state{fill:none;stroke:#10203a;stroke-width:1;stroke-opacity:.75}
#over line{stroke:#10203a;stroke-opacity:.16;stroke-width:1}
#over text{font-family:inherit;paint-order:stroke;stroke:#fff;stroke-width:3px;stroke-linejoin:round}
#over .deg{font-size:11px;fill:#33415c;font-variant-numeric:tabular-nums}
#over .name{font-size:12px;font-weight:700;fill:#10203a;text-anchor:middle}
#over .other{font-size:11.5px;font-style:italic;fill:#66738c;text-anchor:middle}
#over .site{fill:#10203a;stroke:#fff;stroke-width:1.5}#over .test{fill:#fff;stroke:#10203a;stroke-width:1.5}
#pins .pin.dot{width:22px;height:22px;padding:0;border-radius:50%;border:2px solid #fff;text-align:center}
#card.right{left:auto;right:16px}
#card{position:absolute;left:16px;top:54px;width:320px;max-height:calc(100% - 70px);overflow:auto;background:#fff;border:1px solid var(--line);border-radius:14px;padding:14px 16px;font-size:13px;line-height:1.45;box-shadow:0 18px 44px -18px #10203a80;z-index:4}
#card h3{font-size:16px;line-height:1.3;margin:0 26px 2px 0;text-transform:none;letter-spacing:0;color:var(--ink)}#card .where{color:var(--muted);margin:0 0 10px;font-size:12.5px}
#card .x{position:absolute;right:8px;top:8px;width:28px;height:28px;border:0;border-radius:8px;background:var(--panel2);color:var(--ink);font-size:18px;line-height:1;padding:0;cursor:pointer}
#card .sec{display:block;font-size:12.5px;margin-bottom:2px}
#card .why{width:100%;border-collapse:collapse}#card .why td{padding:4px 0;border-bottom:1px solid var(--line);vertical-align:top;font-weight:600}
#card .why .muted{font-weight:400;font-size:12px}#card .why td.e{width:108px;text-align:right;white-space:nowrap}
#card .why i{display:block;height:6px;border-radius:3px;background:#e8283f;margin:3px 0 0 auto}#card .why i.down{background:#9aa4b8}
#card .todo{margin:10px 0 0;padding:9px 11px;border-radius:10px;background:var(--panel2)}
#card .under{margin:10px 0 0}
#card a.dive{display:block;margin-top:10px;text-align:center;background:var(--acc);color:#fff!important;font-weight:700;border-radius:10px;padding:9px;text-decoration:none}
#pins button.pin.grab{cursor:grab;touch-action:none;padding:8px 12px;outline:2px solid var(--acc)}#pins button.pin.grab:active{cursor:grabbing}
.world::after{content:"";position:absolute;inset:0;background:#0a1130;opacity:0;pointer-events:none;transition:opacity .8s ease-in;z-index:5}
.diving .world::after{opacity:1}
.nogl{position:absolute;inset:0;display:grid;place-items:center;padding:24px;text-align:center}
.proofs{max-width:1500px;margin:0 auto;padding:22px 20px 48px}
.proofs .card{min-width:0;overflow-x:auto}
.proofs>h2:first-child{font-size:20px;margin:0 0 4px}
.proofs svg.map text{fill:#44506a}
.proofs svg.map{display:block;max-width:900px;margin:0 auto}
svg.map{background:#f4f7fd}
.proofs table.t td{border-bottom-color:var(--line)}
.proofs table.t tr:hover td{background:var(--panel2)}
.proofs .note{background:var(--panel2);color:var(--ink)}
.proofs code{background:var(--panel2)}
@media(max-width:900px){.space{grid-template-columns:1fr;grid-template-rows:62vh auto;height:auto}.space .world{order:-1}.space .panel{border-right:0}.wchart,.how{display:none}}
"#;
