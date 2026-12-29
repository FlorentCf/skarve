"use strict";

const $ = id => document.getElementById(id);
const db = JSON.parse($("record").textContent);
const columns = [
  "panel", "case", "selection", "cpus", "target", "rival", "clock", "horizon",
  "kind", "scope", "n", "run", "target_ms", "rival_ms", "ratio", "low", "high",
  "direction", "loss_over_5", "stage", "target_preparation_ms", "rival_preparation_ms",
  "reason", "conflict"
];
const pairs = db.pairs.map(row => Object.fromEntries(columns.map((key,i) => [key, row[i]])));
const intFmt = new Intl.NumberFormat("en-US");
const number = v => intFmt.format(v);
const f = (v,places=3) => v == null ? "—" : v.toFixed(places);
const word = v => v == null ? "—" : typeof v === "object" ? JSON.stringify(v) : String(v);
const unique = values => [...new Set(values)].sort();
const actionBase = "https://github.com/FlorentCf/skarve/actions/runs/";
function tag(name, text=null, cls="") {
  const e = document.createElement(name);
  if (text != null) e.textContent = text;
  if (cls) e.className = cls;
  return e;
}
function cell(tr, value, cls="") {
  const item = tag("td", value, cls);
  tr.append(item);
  return item;
}
function choices(id, list, selected=null) {
  $(id).replaceChildren(...list.map(v => {
    const [value, title] = Array.isArray(v) ? v : [v,v];
    return new Option(title,value);
  }));
  if (selected != null) $(id).value = selected;
}
function kpis(id,stats) {
  $(id).replaceChildren(...stats.map(([label,value,cls]) => {
    const item = tag("div",null,"stat");
    item.append(tag("span",label),tag("strong",value,cls));
    return item;
  }));
}
function readCount(id) {
  const input = $(id);
  return Math.min(Number(input.max),Math.max(1,Math.trunc(input.valueAsNumber || 1)));
}
function sourceLink(run) {
  const link = tag("a","Run "+run+" ↗");
  link.href = actionBase + run;
  link.target = "_blank";
  link.rel = "noopener noreferrer";
  return link;
}
for (const tab of document.querySelectorAll("nav button")) {
  tab.onclick = () => {
    for (const other of document.querySelectorAll("nav button")) {
      other.setAttribute("aria-pressed",String(other === tab));
      $(other.dataset.view).hidden = other !== tab;
    }
  };
}

const panels = [
  ["registered","Registered 9"],["versions","Same-path vs RC"],["specialist","Four-call family"],["primary","Paired 9"],
  ["coverage","Coverage"],["indexes","Readers and conversions"],["sparse","Sparse"],["startup","Cold start"],
  ["fixed","Fixed zones"],["arrivals","Sequential arrivals"],["bundle","Four-layer bundle"],
  ["belgium","Belgian stacks"],["known","Known stacks"],["unseen","Unseen stacks"],["positions","Cogzilla columns"],
  ["blocks","Cogzilla partitions"],
  ["*","All comparisons"]
];
const groups = [["external","External readers"],["previous","Previous engine"],["internal","Internal controls"],["*","All groups"]];
const selectKeys = ["target","cpus","clock","selection","horizon"];
const initial = {panel:"registered", kind:"external", target:"*", cpus:"*", clock:"*", selection:"*",
                 horizon:"*", focus:"*", find:"", order:"small"};
function configure() {
  choices("panel",panels);
  choices("kind",groups);
  for (const key of selectKeys) {
    const list = unique(pairs.map(r => r[key]).filter(v => v != null));
    const labels = {skarve:"Registered Direct","skarve-skv":"Registered SKV",auto:"Auto SKV",
                    direct:"Direct",plan:"TIFF plan","direct-cog":"Direct on COG","plan-cog":"Plan on COG","plan-skv":"SKV plan","plan-disk":"Disk plan"};
    const display = list.map(v => [v,key === "target" ? labels[v] ?? v : key === "horizon" && v === 0 ? "Later calls" : v]);
    choices(key,[["*",key === "selection" ? "Any selection" : "Any"],...display]);
  }
  choices("focus",[["*","All rows"],["flagged","Over 5% slower"],["loss","Loss interval"],
    ["win","Win interval"],["equivalent","Equivalent"],["inconclusive","Inconclusive"],
    ["excluded","Excluded"],["conflict","Conflicting stages"]]);
  choices("order",[["small","Lowest ratio"],["large","Highest ratio"],["work","Workload"],["gap","Largest time gap"]]);
}
function detail(r) {
  const box = $("info");
  const rows = tag("dl");
  const describe = (k,v) => rows.append(tag("dt",k),tag("dd",word(v)));
  describe("Workload",r.case+" · "+r.selection+" · "+r.cpus+" CPU"+(r.cpus === 1 ? "" : "s"));
  describe("Panel",r.panel+" · "+r.kind+" · "+r.clock);
  describe("Target and rival",r.target+" vs "+r.rival);
  if (db.readers[r.rival]) {
    describe("Project",db.readers[r.rival].project);
    describe("Method",db.readers[r.rival].recipe);
  }
  describe("Horizon",r.horizon === 0 ? "Median of calls 2–4" : r.horizon);
  if (r.stage) describe("Selected stage",r.stage+(r.conflict ? " · conflicting repeat" : ""));
  if (r.n) {
    describe("Paired rounds",r.n);
    describe("Target ms",f(r.target_ms,6));
    describe("Rival ms",f(r.rival_ms,6));
    if (r.clock === "all-in") {
      describe("Builds included",f(r.target_preparation_ms,6)+" ms vs "+f(r.rival_preparation_ms,6)+" ms");
    }
    describe("Paired ratio",f(r.ratio,9));
    describe(r.scope === "pointwise" ? "95% pointwise" : "Simultaneous",f(r.low,6)+" – "+f(r.high,6));
    describe("Direction",r.direction+" · "+r.scope);
    describe("Over 5% slower",r.loss_over_5 ? "Yes" : "No");
  } else describe("Exclusion",r.reason);
  const note = r.scope === "pointwise" ? "This is a descriptive comparison. Its interval has no family-wide adjustment." :
     r.scope === "specialist" ? "Separate 54-comparison family. Includes operator construction and four requests." :
     "Registered family of 306 comparisons. Only the locked confirmation rule can change the selected stage.";
  box.replaceChildren(tag("p",note),rows,sourceLink(r.run));
  $("detail").showModal();
}
const pageSize = 25;
let filtered = [], page = 0;
function drawRows() {
  const offset = page*pageSize;
  const body = $("results");
  body.replaceChildren();
  for (const r of filtered.slice(offset,offset+pageSize)) {
    const tr = tag("tr");
    cell(tr,r.panel).append(tag("small",r.scope));
    const key = cell(tr,r.case);
    if (["belgium","known","unseen","positions","blocks"].includes(r.panel)) key.append(tag("small",r.selection));
    cell(tr,r.cpus,"num");
    cell(tr,r.target);
    cell(tr,r.rival);
    const clock = cell(tr,r.clock);
    if (["fixed","arrivals","bundle"].includes(r.panel) && r.horizon != null)
      clock.append(tag("small",r.horizon === 0 ? "calls 2–4" : (r.clock === "increment" ? "layer " : "through ")+r.horizon));
    cell(tr,f(r.target_ms),"num");
    cell(tr,f(r.rival_ms),"num");
    const link = tag("button",r.n ? f(r.ratio,4)+"×" : "Why?",r.loss_over_5 ? "ratio bad" : "ratio");
    link.onclick = () => detail(r);
    link.title = "Inspect "+r.case+" "+r.cpus+" CPU · "+r.target+" vs "+r.rival;
    cell(tr,null,"num").append(link);
    const decision = cell(tr);
    decision.append(tag("span",r.direction,"pill "+r.direction));
    if (r.conflict || r.loss_over_5) decision.append(tag("small",r.conflict ? "stage conflict" : "over 5% slower"));
    body.append(tr);
  }
  if (!filtered.length) {
    const tr = tag("tr");
    cell(tr,"No matching comparisons. Change a filter or reset the study.").colSpan = 10;
    body.append(tr);
  }
  $("range").textContent = filtered.length ? number(offset+1)+"–"+number(Math.min(offset+pageSize,filtered.length))+" of "+number(filtered.length) : "No results";
  $("back").disabled = page === 0;
  $("forward").disabled = offset+pageSize >= filtered.length;
  $("csv").disabled = !filtered.length;
}
function refresh() {
  const opts = Object.fromEntries(Object.keys(initial).map(k => [k,$(k).value]));
  const search = opts.find.toLowerCase().trim().split(/\s+/);
  const eligible = r => {
    if (opts.panel === "versions") {
      if (!((r.target === "direct" && r.rival === "rc-direct") ||
            (r.target === "direct-cog" && r.rival === "rc-direct-cog") ||
            (r.target === "auto" && r.rival === "rc-skv"))) return false;
    } else if (opts.panel === "specialist" ? r.scope !== "specialist" : opts.panel !== "*" && r.panel !== opts.panel) return false;
    for (const key of ["kind",...selectKeys]) if (opts[key] !== "*" && String(r[key]) !== opts[key]) return false;
    if (opts.focus === "flagged" ? !r.loss_over_5 : opts.focus === "conflict" ? !r.conflict :
        opts.focus !== "*" && opts.focus !== r.direction) return false;
    const alias = r.rival === "terrio-reducer" ? "Terrio.ZonalReducer" : "";
    const desc = [r.case,r.rival,db.readers[r.rival]?.project,alias].join(" ").toLowerCase();
    return search.every(term => desc.includes(term));
  };
  filtered = pairs.filter(eligible);
  const byName = (a,b) => a.case.localeCompare(b.case) || a.cpus-b.cpus || a.rival.localeCompare(b.rival);
  const order = {small:(a,b) => a.ratio-b.ratio, large:(a,b) => b.ratio-a.ratio,
                 work:byName, gap:(a,b) => (b.target_ms-b.rival_ms)-(a.target_ms-a.rival_ms)};
  filtered.sort((a,b) => Boolean(b.n)-Boolean(a.n) || order[opts.order](a,b) || byName(a,b));
  const scopes = unique(filtered.map(r => r.scope));
  $("method").textContent = scopes.length !== 1 ? "Different clocks and prefixes may overlap. Only count decisions within a single family." :
    scopes[0] === "registered" ? "Simultaneous limits over 306 registered slots with the conditional confirmation rule. Existing SKV files are priced at query time." :
    scopes[0] === "specialist" ? "Simultaneous limits over 54 fixed and sequential comparisons. Each side pays construction and all four calls." :
    "Pointwise 95% limits only. Overlapping comparisons describe the same trials. The all-in clock adds conversion to both sides where applicable.";
  const count = fn => number(filtered.filter(fn).length);
  kpis("kpis",[
    ["Eligible",count(r => r.n)],["Win intervals",count(r => r.direction === "win"),"good"],
    ["Loss intervals",count(r => r.direction === "loss"),"bad"],
    ["Equivalent",count(r => r.direction === "equivalent")],["Inconclusive",count(r => r.direction === "inconclusive")],
    ["Excluded",count(r => !r.n)],["Over 5% slower",count(r => r.loss_over_5),"bad"]
  ]);
  page = 0;
  drawRows();
}
function reset() {
  for (const [k,v] of Object.entries(initial)) $(k).value = v;
  $("kind").disabled = false;
  refresh();
}
$("filters").oninput = event => {
  if (event.target.id === "panel") {
    const versions = $("panel").value === "versions";
    if (versions || $("kind").disabled) $("kind").value = versions ? "previous" : "external";
    $("kind").disabled = versions;
  }
  refresh();
};
$("reset").onclick = reset;
$("back").onclick = () => { page--; drawRows(); };
$("forward").onclick = () => { page++; drawRows(); };
$("csv").onclick = () => {
  const quote = value => value == null ? "" : '"'+word(value).replaceAll('"','""')+'"';
  const keys = [...columns,"project"];
  const lines = filtered.map(r => keys.map(k => quote(k==="project" ? db.readers[r.rival]?.project ?? "Skarve" : r[k])).join(","));
  const file = new Blob([[keys.join(","),...lines,""].join("\r\n")],{type:"text/csv;charset=utf-8"});
  const link = tag("a");
  link.download = "skarve-d4207ab-"+$("panel").value.replace("*","all")+".csv";
  link.href = URL.createObjectURL(file);
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href),1000);
};
configure();
reset();

function svg(name,attrs,text=null) {
  const shape = document.createElementNS("http://www.w3.org/2000/svg",name);
  for (const [k,v] of Object.entries(attrs)) shape.setAttribute(k,v);
  if (text != null) shape.textContent = text;
  return shape;
}
function plot(rows,step) {
  const board = $("trend");
  board.replaceChildren();
  const values = rows.map(([p,r]) => r-p);
  const a = Math.min(0,...values), b = Math.max(0,...values);
  const delta = Math.max(.001,b-a);
  const x = t => 102+76*Math.log2(t);
  const y = ms => 24+239*(b-ms)/delta;
  for (let i=0;i<5;i++) {
    const ms = b-(b-a)*i/4;
    board.append(svg("line",{x1:x(1),y1:y(ms),x2:x(1024),y2:y(ms),stroke:"#dce4e8"}));
    board.append(svg("text",{x:92,y:y(ms)+5,"text-anchor":"end"},f(ms,1)));
  }
  for (let power=0;power<=10;power+=2) {
    const t = 2**power;
    board.append(svg("line",{x1:x(t),x2:x(t),y1:24,y2:263,stroke:"#e5edf1"}));
    board.append(svg("text",{x:x(t),y:299,"text-anchor":"middle"},t));
  }
  board.append(svg("line",{x1:x(1),x2:x(1024),y1:y(0),y2:y(0),stroke:"#536e7e","stroke-width":1.5}));
  const coords = values.map((n,i) => x(i+1)+","+y(n)).join(" ");
  board.append(svg("polyline",{points:coords,fill:"none",stroke:"#086853","stroke-width":3,"stroke-linejoin":"round"}));
  board.append(svg("line",{x1:x(step),x2:x(step),y1:15,y2:270,stroke:"#1c436a","stroke-dasharray":"5 6","stroke-width":2}));
  board.append(svg("circle",{cx:x(step),cy:y(values[step-1]),r:6,fill:values[step-1]>0?"#076851":"#9c3120",stroke:"white","stroke-width":2}));
  board.setAttribute("aria-label","Marginal time saved at call "+step+" is "+f(values[step-1])+" milliseconds. See selected call in the table.");
}
function trajectory() {
  const step = readCount("step");
  const rows = db.trajectory[$("longcpu").value+"/"+$("longrival").value];
  $("scrub").value = step;
  const [ours,theirs,ratio,flagged] = rows[step-1];
  kpis("longkpis",[
    ["Through call",step],["Plan ms",f(ours)],["Rival ms",f(theirs)],
    ["Rival ÷ plan",f(ratio,5)+"×",flagged ? "bad" : ""],["Over 5% slower",flagged ? "Yes" : "No"]
  ]);
  plot(rows,step);
  const leads = rows.map(r => r[2]>1);
  const first = leads.indexOf(true)+1;
  const sustained = leads.lastIndexOf(false)+2;
  const changes = leads.filter((lead,i) => i>0 && lead !== leads[i-1]).length;
  $("crossing").textContent = (first ? "The plan first leads on paired medians at call "+first : "The plan never leads on paired medians")+
    (sustained <= rows.length ? " and stays ahead from call "+sustained+"." : ". It has no sustained lead through call 1,024.")+
    " The ordering changes "+number(changes)+" time"+(changes === 1 ? "" : "s")+
    ". The plan trails by over 5% on "+number(rows.filter(r => r[3]).length)+" of 1,024 prefixes.";
  $("prefixes").replaceChildren();
  const milestones = new Set([1,4,16,64,256,1024,step]);
  for (const i of [...milestones].sort((a,b) => a-b)) {
    const [p,r,value,slow] = rows[i-1];
    const tr = tag("tr",null,i === step ? "selected" : "");
    cell(tr,number(i));
    for (const total of [p,r]) cell(tr,f(total,6),"num");
    cell(tr,f(value,6)+"×","num");
    cell(tr,slow ? "Yes" : "No",slow ? "bad" : "");
    $("prefixes").append(tr);
  }
}
function selectLong() {
  const methods = Object.keys(db.trajectory).filter(k => k.startsWith($("longcpu").value+"/")).map(k => k.split("/")[1]);
  choices("longrival",methods,methods.includes($("longrival").value) ? $("longrival").value : methods[0]);
  trajectory();
}
choices("longcpu",unique(Object.keys(db.trajectory).map(k => k.split("/")[0])));
$("longcpu").onchange = selectLong;
$("longrival").onchange = trajectory;
$("step").oninput = trajectory;
$("step").onchange = () => { $("step").value = readCount("step"); trajectory(); };
$("scrub").oninput = () => { $("step").value = $("scrub").value; trajectory(); };
selectLong();

function costs() {
  const n = readCount("quantity");
  const rows = db.layouts.filter(r => r[1] === $("costcase").value && r[2] === $("costsel").value && String(r[3]) === $("costcpu").value);
  const results = rows.map(r => ({
    engine:r[4], build:r[5], query:r[6], total:r[5]+n*r[6], bytes:r[8], first:r[9],
    predictor:r[10], edge:r[11], layout:r[12], group:r[13]
  }));
  const direct = {engine:"direct",build:0,query:rows[0][7],total:n*rows[0][7]};
  const auto = results.find(r => r.engine === "auto");
  results.push(direct);
  results.sort((a,b) => a.total-b.total);
  const best = results[0], worst = results[results.length-1];
  const windows = db.windows.filter(r => r[0] === rows[0][1] && r[1] === rows[0][2] && r[2] === rows[0][3])
    .sort((a,b) => a[4]-b[4]);
  const active = windows.find(r => n >= r[4] && (r[5] == null || n <= r[5]));
  const lowest = results.find(r => r.engine === active?.[3]);
  $("steps").replaceChildren(...windows.map(w => {
    const [,,,method,lo,hi] = w;
    const label = hi == null ? number(lo)+"+" : hi === lo ? number(lo) : number(lo)+"–"+number(hi);
    const button = tag("button",label+"  ·  "+method);
    button.setAttribute("aria-pressed",String(w === active));
    button.disabled = lo > Number($("quantity").max);
    button.onclick = () => {
      $("quantity").value = lo;
      costs();
      $("steps").querySelector("button[aria-pressed=true]")?.focus({preventScroll:true});
    };
    return button;
  }));
  kpis("costkpis",[
    ["Direct total ms",f(direct.total)],["Auto total ms",f(auto?.total)],
    ["Auto first cheaper",auto ? auto.first ?? "Never" : "Unavailable"],
    ["Lowest d4207ab",lowest?.engine ?? "Tie"],["Lowest total ms",f(lowest?.total),"good"]
  ]);
  $("bands").replaceChildren(document.createTextNode("Selected bands "+rows[0][14].join(", ")+". The shaded row marks explicit auto. First cheaper compares each setting with Direct. "),sourceLink(rows[0][15]));
  $("recipes").replaceChildren();
  for (const r of results) {
    const tr = tag("tr",null,r === auto ? "selected" : "");
    const name = cell(tr,r.engine);
    if (r !== direct) name.append(tag("small",r.layout+" · group "+r.group));
    cell(tr,r.predictor ?? "—");
    cell(tr,r.edge ?? "—","num");
    cell(tr,r.bytes ? f(r.bytes/1048576,2) : "—","num");
    for (const ms of [r === direct ? null : r.build,r.query,r.total]) cell(tr,f(ms),"num");
    const bar = tag("span");
    const parent = tag("div",null,"track");
    const fill = tag("i");
    fill.style.width = (100*r.total/worst.total)+"%";
    parent.title = f(r.total/best.total,3)+"× the lowest measured control or layout total";
    parent.append(fill);
    bar.append(parent);
    cell(tr).append(bar);
    cell(tr,r === direct ? "—" : r.first == null ? "Never" : number(r.first),"num");
    $("recipes").append(tr);
  }
}
function byCpu() {
  const list = unique(db.layouts.filter(r => r[1] === $("costcase").value && String(r[3]) === $("costcpu").value).map(r => r[2]));
  choices("costsel",list,list.includes($("costsel").value) ? $("costsel").value : list[0]);
  costs();
}
function byCase() {
  const list = unique(db.layouts.filter(r => r[1] === $("costcase").value).map(r => String(r[3])));
  choices("costcpu",list,list.includes($("costcpu").value) ? $("costcpu").value : list[0]);
  byCpu();
}
choices("costcase",unique(db.layouts.map(r => r[1])));
$("costcase").onchange = byCase;
$("costcpu").onchange = byCpu;
$("costsel").onchange = costs;
$("quantity").oninput = costs;
$("quantity").onchange = () => { $("quantity").value = readCount("quantity"); costs(); };
byCase();
