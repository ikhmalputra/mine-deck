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
    Engines,
}

const LINKS: [(Nav, &str, &str, &str); 6] = [
    (Nav::Deck, "/", "Deck", "◈"),
    (Nav::Discovery, "/discovery", "Discovery", "◎"),
    (Nav::Data, "/data", "Data", "▦"),
    (Nav::Exploration, "/exploration", "Exploration", "⟂"),
    (Nav::Processing, "/processing", "Processing", "⚙"),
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
                    div.demo { b { "Demo data." } " This tenement and every number on it are invented so the centres have something to work on. Load real data in the Data centre to replace it." }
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

const CSS: &str = r#"
.scene{display:grid;grid-template-columns:minmax(0,1fr) 330px;gap:12px;margin:10px 0 16px}
.scene .view{position:relative;height:72vh;min-height:460px;border:1px solid var(--line);border-radius:12px;overflow:hidden;background:#0b0f17}
.scene canvas{width:100%;height:100%;display:block;cursor:grab;touch-action:none}
.scene .hud{position:absolute;inset:0;pointer-events:none;overflow:hidden}
.scene .lbl{position:absolute;left:0;top:0;font-size:10px;color:#c9d1d9;background:#0b0f17b0;padding:0 3px;border-radius:3px;white-space:nowrap}
.scene .keys{position:absolute;left:10px;bottom:8px;font-size:11px;color:var(--muted);pointer-events:none}
.scene .tip{position:absolute;right:10px;top:10px;background:#0b0f17e6;border:1px solid var(--line);border-radius:8px;padding:8px 10px;font-size:12px;max-width:280px}
.ctl3d{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:12px;display:flex;flex-direction:column;gap:8px;max-height:72vh;overflow:auto}
.ctl3d>*{flex-shrink:0}
.ctl3d .modes{display:grid;grid-template-columns:1fr 1fr;gap:6px}
.ctl3d .modes label{display:block;cursor:pointer}
.ctl3d .modes input{display:none}
.ctl3d .modes span{display:block;text-align:center;padding:7px 6px;border:1px solid var(--line);border-radius:8px;background:var(--panel2);font-size:12px}
.ctl3d .modes input:checked+span{border-color:var(--acc);color:var(--acc);box-shadow:inset 0 0 0 1px var(--acc)}
.ctl3d .time{display:flex;gap:8px;align-items:center}
.ctl3d .time .c3{flex:1}
.ctl3d .play{background:var(--acc);color:#1a1405;border:0;font-weight:600;padding:6px 12px;cursor:pointer;white-space:nowrap}
.c3{display:grid;grid-template-columns:1fr auto auto;grid-template-areas:"l o u" "i i i";gap:0 4px;font-size:12px;margin:4px 0}
.c3 span{grid-area:l;color:var(--muted)}.c3 output{grid-area:o}.c3 i{grid-area:u;color:var(--muted);font-style:normal}
.c3 input{grid-area:i;width:100%;accent-color:var(--acc)}
.ctl3d .story{font-size:13px;line-height:1.45;margin:0;min-height:5.5em;border-left:3px solid var(--acc);padding-left:8px}
.ctl3d .layers{display:grid;grid-template-columns:1fr 1fr;font-size:12px;gap:2px}
.ctl3d details summary{cursor:pointer;font-weight:600;font-size:12px;margin:4px 0}
.tchart .tb{fill:#34445f}.tchart .tb.on{fill:var(--acc)}
.tchart .tl,.qchart .tl{fill:var(--muted);font-size:10px}
.scene .lbl.tgt{background:#e2b44a;color:#1b1405;font-weight:700}.scene .lbl.tgt.hot{outline:2px solid #fff}.scene .lbl.nxt{background:#4fb3a9;color:#08201d;font-weight:700}.scene .lbl.sheet{background:#0b0f17d0;color:#e6ebf3;font-size:11px;font-weight:600}
.ctlsx .ev{cursor:pointer;font-size:12px;padding:5px 8px}
@media(max-width:900px){.scene{grid-template-columns:1fr}.scene .view{height:55vh}.ctl3d{max-height:none}}
.deep{margin:14px 0}.deep>summary{cursor:pointer;list-style:none;background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:12px 16px;font-weight:600;color:var(--acc)}.deep>summary::before{content:'▸ ';}.deep[open]>summary::before{content:'▾ ';}.deep[open]>summary{margin-bottom:12px}
.sim{display:grid;grid-template-columns:minmax(0,1fr) 320px;gap:12px;margin:10px 0 16px}
.sim .simview{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:12px 14px}
.sim canvas.plant{width:100%;height:300px;display:block}
.sim canvas.trend{width:100%;height:230px;display:block;margin-top:6px}
.ctlsx{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:12px;display:flex;flex-direction:column;gap:4px}
.ctlsx .time{display:flex;gap:8px}
.ctlsx .play{background:var(--acc);color:#1a1405;border:0;font-weight:600;padding:6px 12px;cursor:pointer}
.ctlsx .restart,.ctlsx .upset{cursor:pointer}
.ctlsx .upset.on{background:transparent;border:1px solid var(--acc);color:var(--acc)}
.ctlsx .story{font-size:13px;line-height:1.45;margin:4px 0;min-height:7em;border-left:3px solid var(--acc);padding-left:8px}
.ctlsx h4{margin:6px 0 0;font-size:12px}
@media(max-width:900px){.sim{grid-template-columns:1fr}}
:root{--bg:#0e1420;--panel:#151d2c;--panel2:#1b2537;--line:#28344a;--ink:#e6ebf3;--muted:#93a0b5;--acc:#e2b44a;--acc2:#4fb3a9;--bad:#e0604f;--warn:#e2a03f;--ok:#58b87a}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--ink);font:14px/1.45 system-ui,-apple-system,Segoe UI,Roboto,sans-serif}
a{color:var(--acc)}
header.top{display:flex;align-items:center;gap:20px;padding:10px 20px;background:#0a0f18;border-bottom:1px solid var(--line);position:sticky;top:0;z-index:5;flex-wrap:wrap}
.brand{font-weight:700;font-size:16px;color:var(--ink);text-decoration:none;display:flex;gap:8px;align-items:center}
.logo{color:var(--acc)}
header nav{display:flex;gap:4px;flex-wrap:wrap}
header nav a{color:var(--muted);text-decoration:none;padding:6px 12px;border-radius:6px;display:flex;gap:6px;align-items:center}
header nav a:hover{background:var(--panel2);color:var(--ink)}
header nav a.on{background:var(--panel2);color:var(--ink);box-shadow:inset 0 -2px 0 var(--acc)}
.ic{opacity:.8}
.proj{margin-left:auto;color:var(--muted);font-size:12px}
.demo{background:#3a2d12;color:#f1dca4;padding:7px 20px;font-size:13px;border-bottom:1px solid #5a4420}
main{padding:18px 20px 40px;max-width:1500px;margin:0 auto}
h1{font-size:22px;margin:4px 0 2px}
h2{font-size:15px;margin:0 0 10px;color:var(--ink)}
h3{font-size:13px;margin:14px 0 6px;color:var(--muted);text-transform:uppercase;letter-spacing:.04em}
.lede{color:var(--muted);margin:0 0 16px;max-width:900px}
.grid{display:grid;gap:14px}
.g2{grid-template-columns:minmax(0,1.5fr) minmax(0,1fr)}
.g2e{grid-template-columns:1fr 1fr}
.g3{grid-template-columns:repeat(3,minmax(0,1fr))}
.g4{grid-template-columns:repeat(4,minmax(0,1fr))}
.side{grid-template-columns:300px minmax(0,1fr)}
@media(max-width:1000px){.g2,.g2e,.g3,.g4,.side{grid-template-columns:1fr}}
.card{background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:14px 16px;min-width:0}
.card.tight{padding:10px 12px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px;margin-bottom:14px}
.stat{background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:10px 14px}
.sl{color:var(--muted);font-size:12px}
.sv{font-size:22px;font-weight:650;margin-top:2px;font-variant-numeric:tabular-nums}
.sn{color:var(--muted);font-size:11.5px;margin-top:2px}
.ctl{display:grid;grid-template-columns:1fr 64px 34px;grid-template-areas:"l l l" "i o u";gap:2px 6px;margin:0 0 10px;align-items:center}
.ctl .cl{grid-area:l;color:var(--muted);font-size:12.5px}
.ctl input[type=range]{grid-area:i;width:100%;accent-color:var(--acc)}
.ctl output{grid-area:o;text-align:right;font-variant-numeric:tabular-nums}
.ctl input[type=number]{grid-column:1/3;grid-row:2;width:100%}
.ctl .u{grid-area:u;color:var(--muted);font-size:12px}
input,select,textarea,button{font:inherit;color:var(--ink);background:var(--panel2);border:1px solid var(--line);border-radius:6px;padding:5px 8px}
textarea{width:100%;font-family:ui-monospace,monospace;font-size:12px}
button,.btn{background:var(--acc);color:#1b1405;border:0;font-weight:600;cursor:pointer;padding:6px 12px;border-radius:6px;text-decoration:none;display:inline-block}
button.sec,.btn.sec{background:var(--panel2);color:var(--ink);border:1px solid var(--line)}
button:hover,.btn:hover{filter:brightness(1.1)}
.row{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
.row>label{display:flex;flex-direction:column;gap:2px;color:var(--muted);font-size:12px}
table.t{width:100%;border-collapse:collapse;font-size:12.5px;font-variant-numeric:tabular-nums}
table.t th{position:sticky;top:0;background:var(--panel2);text-align:left;color:var(--muted);font-weight:600;padding:5px 8px;border-bottom:1px solid var(--line);white-space:nowrap}
table.t td{padding:4px 8px;border-bottom:1px solid #1f2a3d;white-space:nowrap}
table.t td.n,table.t th.n{text-align:right}
table.t td.wrap{white-space:normal;min-width:220px}
table.t tr:hover td{background:#18233a}
.scroll{overflow:auto;max-height:560px;border:1px solid var(--line);border-radius:8px}
.muted{color:var(--muted)}
.small{font-size:12px}
svg{display:block;width:100%;height:auto}
svg text{fill:var(--muted);font-size:11px;font-family:inherit}
svg .frame{fill:none;stroke:var(--line)}
svg .tick{stroke:var(--line)}
svg .al{fill:var(--muted);font-size:11.5px}
svg .bar{fill:var(--acc2)}
svg .marker{stroke:var(--acc);stroke-dasharray:4 3;stroke-width:1.5}
svg .ml{fill:var(--acc);font-size:11px;font-weight:600}
svg .zero{stroke:#55627a;stroke-dasharray:3 3}
svg .dot{fill:var(--acc2);fill-opacity:.55}
svg.map{background:#0b111b;border-radius:8px;cursor:crosshair}
.legend{display:flex;gap:10px;flex-wrap:wrap;align-items:center;color:var(--muted);font-size:12px;margin:6px 0}
.legend i{display:inline-block;width:11px;height:11px;border-radius:2px;margin-right:4px;vertical-align:-1px}
.legend .bar{display:inline-block;width:160px;height:10px;border-radius:3px}
.badge{display:inline-block;font-size:10.5px;padding:1px 7px;border-radius:9px;font-weight:600;vertical-align:1px;margin-left:6px;letter-spacing:.02em}
.b-ref{background:#173a28;color:#8fe0ab}
.b-rule{background:#16324a;color:#8cc4f0}
.b-screen{background:#3b2f14;color:#f0cf7d}
.b-assume{background:#3d1f2a;color:#f0a3b6}
.pill{display:inline-block;padding:1px 8px;border-radius:9px;font-size:11.5px;font-weight:600}
.pass{background:#173a28;color:#8fe0ab}.warn{background:#3b2f14;color:#f0cf7d}.fail{background:#43201c;color:#f3a296}
.centres{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}
@media(max-width:900px){.centres{grid-template-columns:1fr}}
a.centre{display:block;text-decoration:none;color:var(--ink);background:linear-gradient(160deg,#1a2436,#121a28);border:1px solid var(--line);border-radius:12px;padding:16px 18px;transition:border-color .15s}
a.centre:hover{border-color:var(--acc)}
.centre .ct{font-size:18px;font-weight:650;display:flex;gap:10px;align-items:center}
.centre .ct span{color:var(--acc);font-size:20px}
.centre p{color:var(--muted);margin:6px 0 10px}
.centre .kp{display:flex;gap:18px;flex-wrap:wrap}
.centre .kp div{font-size:12px;color:var(--muted)}
.centre .kp b{display:block;font-size:17px;color:var(--ink)}
.chain{display:flex;gap:6px;flex-wrap:wrap;margin:8px 0 18px}
.chain span{background:var(--panel2);border:1px solid var(--line);border-radius:16px;padding:3px 10px;font-size:12px;color:var(--muted)}
.chain span.hit{border-color:var(--acc);color:var(--ink)}
.tabs{display:flex;gap:4px;flex-wrap:wrap;margin-bottom:12px}
.tabs a{padding:5px 12px;border-radius:6px;background:var(--panel2);color:var(--muted);text-decoration:none;border:1px solid var(--line);font-size:13px}
.tabs a.on{color:var(--ink);border-color:var(--acc)}
.note{border-left:3px solid var(--acc);background:#1a2232;padding:8px 12px;border-radius:0 6px 6px 0;color:#cdd6e4;font-size:13px;margin:10px 0}
.flash{background:#173a28;color:#bff0cf;padding:8px 12px;border-radius:6px;margin-bottom:12px}
.flash.err{background:#43201c;color:#f8c3ba}
details summary{cursor:pointer;color:var(--muted)}
code{background:#0b111b;padding:1px 5px;border-radius:4px}
label.pick input,label.thumb input{position:absolute;opacity:0;pointer-events:none}
label.pick span{display:inline-block;padding:5px 12px;border-radius:6px;background:var(--panel2);border:1px solid var(--line);color:var(--muted);cursor:pointer;font-size:13px}
label.pick input:checked+span{color:#1b1405;background:var(--acc);border-color:var(--acc);font-weight:600}
label.thumb{cursor:pointer;display:block;border:2px solid transparent;border-radius:8px;padding:2px}
label.thumb:has(input:checked){border-color:var(--acc)}
body.busy .out{opacity:.7;transition:opacity .2s}
.hash{font-family:ui-monospace,monospace;font-size:11px;color:var(--muted)}
"#;

const JS: &str = r#"
(function(){
  function show(e){var o=e.target.nextElementSibling;if(e.target.type==='range'&&o&&o.tagName==='OUTPUT'){o.value=e.target.value;}}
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
  document.addEventListener('click',function(e){
    var svg=e.target.closest('svg[data-world]');if(!svg)return;
    var f=document.getElementById(svg.dataset.form);if(!f)return;
    var w=svg.dataset.world.split(',').map(Number);var r=svg.getBoundingClientRect();
    var vw=w[4],vh=w[5],pad=w[6];
    var sx=(e.clientX-r.left)*vw/r.width,sy=(e.clientY-r.top)*vh/r.height;
    var x=w[0]+(sx-pad)/(vw-2*pad)*(w[1]-w[0]);var y=w[2]+(vh-pad-sy)/(vh-2*pad)*(w[3]-w[2]);
    f.querySelector('[name=x]').value=Math.round(x);f.querySelector('[name=y]').value=Math.round(y);
    if(f.classList.contains('live')){go(f);}
  });
})();
"#;
