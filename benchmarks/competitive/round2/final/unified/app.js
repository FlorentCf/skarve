"use strict";

const $ = id => document.getElementById(id);
const db = JSON.parse($("data").textContent);
const last = db.final;
const short = sha => sha.slice(0, 7);
const latest = short(db.release.sha);
const parentId = short(last.parent);
const root = "https://github.com/FlorentCf/skarve";
const archive = `${root}/blob/${db.source}/benchmarks/competitive/`;
const files = [
  ["Original RC", "EXECUTIVE_SUMMARY.md", "METHODS.md", "LOSSES.md",
    "Small overlaps and tied ranks could produce wrong answers."],
  ["Revised RC", "RECHECK.md", "RECHECK_METHODS.md", "RECHECK_LOSSES.md",
    "A valid sliver of a pixel could still disappear."],
  ["Round 1", "v06/README.md", "v06/METHODS.md", "v06/TARGETS.md",
    "Padding changed results and saved plans lost feature IDs."],
  ["Round 2", "round2/README.md", "round2/METHODS.md", "round2/LOSSES.md",
    "A polygon step could change the result and Node could merge distinct IDs."],
  ["Round 2 fixes", "round2/final/README.md", "round2/final/METHODS.md", null,
    "Polygon and ID fixes passed. Only Rwanda admin on 1 CPU was retimed."],
  ["v0.6.0 check", "round2/final/v060/README.md", "round2/final/v060/METHODS.md", null,
    "Release check against c49fa75 · Rwanda admin, 72 layout settings and remote reads."],
  ["Brussels recheck", "round2/final/v060/subset/README.md", "round2/final/v060/subset/METHODS.md", null,
    "Brussels store checks against c49fa75."],
  ["Nine targets", "round2/final/v060/subset/retest/README.md", "round2/final/v060/subset/retest/METHODS.md",
    "round2/final/v060/subset/retest/LOSSES.md", "Nine performance targets against c49fa75."],
  ["Offset fix", "round2/final/v060/subset/retest/cursor/README.md", "round2/final/v060/subset/retest/cursor/METHODS.md",
    "round2/final/v060/subset/retest/cursor/LOSSES.md", "Pointer repair and repeat of the nine targets."]
];
const versions = [...db.versions, last, db.previous, db.subset, db.retest, db.release].map((item, index) => {
  const [name, report, methods, losses, note] = files[index];
  return {...item, id:short(item.sha), name, report, methods, losses, note,
    status:item.status || "HOLD"};
});
const allStudies = versions.filter(v => v.rows);
const builds = new Map(versions.map(v => [v.id, v]));
const tabs = {overview:"Overview", results:"Results", evolution:"Evolution", checks:"Verification"};
const byName = {
  skarve:"Direct", "skarve-skv":"SKV", direct:"Direct", auto:"SKV auto", plan:"ZonalPlan",
  "plan-skv":"Plan on SKV", "plan-disk":"Disk plan", "native-disk":"Native disk plan",
  "terrio-reducer":"Terrio.ZonalReducer", "geohalo-ram":"GeoHalo RAM", "geohalo-npz":"GeoHalo NPZ",
  "extractrs-ram":"extractrs RAM", "rc-direct":"3071aa4 Direct", "rc-skv":"3071aa4 SKV",
  "rc-direct-cog":"3071aa4 Direct COG", "prior-direct":"d4207ab Direct", "prior-auto":"d4207ab SKV",
  "prior-plan":"d4207ab plan", "prior-plan-skv":"d4207ab plan on SKV",
  "gdal-feature":"GDAL feature", "gdal-raster":"GDAL raster", "exact-feature":"exactextract feature",
  "exact-raster":"exactextract raster", exactextractr:"exactextractr", terrio:"Terrio", cogzilla:"Cogzilla",
  geohalo:"GeoHalo", "controlledburn-033":"controlledburn 0.3.3",
  external:"Other tools", internal:"Skarve modes", previous:"Earlier build",
  registered:"Registered", fixed:"Fixed zones", arrivals:"New layers", converted:"Conversion",
  primary:"Primary", bundle:"Four-layer bundle", startup:"Startup", indexes:"Indexes",
  belgium:"Belgian stacks", known:"Known stacks", unseen:"Unseen stacks", blocks:"Blocks",
  sparse:"Sparse", positions:"Positions", coverage:"Coverage",
  query:"Query", total:"Total", reuse:"Later call", increment:"Extra layer", "all-in":"With preparation",
  build:"Build only", unavailable:"Unavailable"
};
const caseNames = {
  three:"3 km circle", thirty:"30 km circle", drive:"Drive times", admin:"Rwanda admin",
  coast:"Coast", boxes:"Boxes", retail:"Retail", hex:"Hexagons", landsat:"Landsat",
  grid_admin:"Admin layers", grid_boxes:"Box layers"
};
const named = key => byName[key] || key;
const workload = key => caseNames[key] || key.replaceAll("_", " ");
const escape = text => String(text).replaceAll("&", "&amp;").replaceAll("<", "&lt;")
  .replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#39;");
const fmt = n => Number(n).toLocaleString("en-US");
const fixed = (n, d=2) => n == null ? "—" : n.toFixed(d);
const ms = (n, d=2) => n == null ? "—" : fixed(n, d) + " ms";
const hash = id => `<code>${id}</code>`;
const iconPaths = {
  next:"m9 6 6 6-6 6", back:"m15 6-6 6 6 6", arrow:"M4 12h16m-6-6 6 6-6 6",
  out:"M6 18 18 6M7 6h11v11", down:"m6 9 6 6 6-6", up:"m6 15 6-6 6 6",
  check:"m5 12 4 4L19 6", clock:"M12 7v5l3 2M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0",
  info:"M12 11v5m0-9v.5M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0",
  hold:"M9 7v10M15 7v10", loss:"m6 6 12 12M6 18 18 6",
  download:"M12 3v12m-5-5 5 5 5-5M4 14v6h16v-6",
  search:"M16 16l5 5m-3-11a8 8 0 1 1-16 0 8 8 0 0 1 16 0",
  sliders:"M3 7h3m4 0h11m-18 10h11m4 0h3M10 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0m8 10a2 2 0 1 1-4 0 2 2 0 1 1 4 0",
  sort:"M8 3v18M4 7l4-4 4 4m4-4v18m-4-4 4 4 4-4"
};
function icon(name, size=17) {
  return `<svg class="icon" aria-hidden="true" width="${size}" height="${size}" viewBox="0 0 24 24"
    fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2">
    <path d="${iconPaths[name]}"/></svg>`;
}
function external(url, label) {
  return `<a class="out" target="_blank" rel="noopener noreferrer" href="${escape(url)}">${label}${icon("out",14)}</a>`;
}
const releaseBase = "round2/final/v060/";
const source = (path, label) => external((path.startsWith(releaseBase)
  ? root + "/blob/codex/competitive-evaluation/benchmarks/competitive/" : archive) + path, label);
const folderFor = v => v.layout ? v.folder + "/" : "round2/final/";
const runLink = number => external(`${root}/actions/runs/${number}`, "Public run " + number);
function choice(value, label, active) {
  return `<option value="${escape(value)}"${String(value) === String(active) ? " selected" : ""}>${escape(label)}</option>`;
}

function unpack(row, id) {
  const item = {id};
  db.categories.forEach((key, j) => { item[key] = db.codes[row[j]]; });
  db.measures.forEach((key, j) => { item[key] = row[j + db.categories.length]; });
  item.formal = ["registered", "specialist"].includes(item.scope);
  item.slower = item.ratio != null && item.ratio < 20/21;
  item.outcome = item.verdict !== "descriptive" ? item.verdict :
    item.slower ? "slower" : item.ratio > 1.05 ? "faster" : "close";
  return item;
}
const eligible = r => r.verdict !== "excluded";
const registered = r => r.scope === "registered" && r.kind === "external";
const specialist = r => r.scope === "specialist";
const externalTest = r => r.formal && r.kind === "external" && eligible(r);
const internal = r => r.scope === "registered" && r.kind === "internal";
const paid = r => r.scope === "conversion" && r.kind === "external" && eligible(r);
const later = r => r.scope === "pointwise" && r.panel === "fixed" && r.target === "plan" &&
  r.clock === "reuse" && r.kind === "external" && eligible(r);
const wins = rows => rows.filter(r => r.verdict === "win").length;
const lossCount = rows => rows.filter(r => r.verdict === "loss").length;
const slowerCount = rows => rows.filter(r => r.slower).length;
for (const v of allStudies) {
  v.rows = v.rows.map(unpack);
  v.formal = v.rows.filter(r => r.formal);
  v.registered = v.formal.filter(r => registered(r) && eligible(r));
  v.external = v.formal.filter(externalTest);
  v.exclusions = v.formal.filter(r => !eligible(r));
  v.internal = v.formal.filter(internal);
  v.specialist = v.formal.filter(specialist);
  v.later = v.rows.filter(later);
  v.paid = v.rows.filter(paid);
}

let selected, tab, params;
function route(view, opts={}, id=selected.id) {
  const query = new URLSearchParams({v:id});
  for (const [k,v] of Object.entries(opts)) {
    if (v !== undefined && v !== null && v !== "") query.set(k, v);
  }
  return `#${view}?${query}`;
}
// replaceState skips hashchange. Keep the current filters when switching builds.
function rememberFilters(url) {
  params = new URLSearchParams(url.split("?")[1]);
  if (location.hash!==url) history.replaceState(null,"",url);
}
function link(text, href, cls="action") {
  return `<a class="${cls}" href="${escape(href)}">${text}</a>`;
}
function see(v, opts, text, cls="action") {
  return link(text, route("results", opts, v.id), cls);
}
function badge(v) {
  const go = v.status === "GO";
  return `<span class="badge ${go ? "go" : "hold"}">${icon(go ? "check" : "hold",16)}${v.status}</span>`;
}
function title(text, side="") {
  return `<div class="pageTitle"><h1>${text}</h1>${side}</div>`;
}
function statusLine(v) {
  return `<div class="release">${badge(v)}<span>${hash(v.id)} ${v.layout ? releaseNote(v) : v.note}</span>
    ${v.gate && v.layout.some(regression) ? regressionLink(v) : link("View checks" + icon("arrow"),route("checks",{},v.id))}</div>`;
}
function options(v) {
  return [...versions].reverse().map(b => choice(b.id, (b.id === parentId ? "Last full test" : b.name) + " · " + b.id, v.id)).join("");
}

function groups(v) {
  return [
    ["Direct", "Original TIFF", "direct"],
    ["Existing SKV", "Already converted", "skv"],
    ["Fixed zones", "Setup + 4 calls", "fixed"],
    ["New layers", "Setup + 4 calls", "arrivals"]
  ].map(([label, hint, group]) => {
    const rows = v.external.filter(r => groupOf(r) === group);
    return {label, hint, group, rows};
  }).filter(g => g.rows.length);
}
function groupOf(row) {
  if (specialist(row)) return row.panel;
  if (registered(row)) return row.target === "skarve" ? "direct" : "skv";
  return "";
}
function summaryCount(v,outcome,count) {
  const title = count + (outcome === "loss" ? (count===1 ? " loss" : " losses") : " uncertain");
  if (count === 0) return `<span class="muted">${title}</span>`;
  return see(v,{outcome},title,outcome==="loss"?"action bad":"action");
}
function breakdown(v) {
  const count = v.external.length;
  const rows = groups(v);
  const ceiling = Math.max(...rows.map(g => g.rows.length));
  return `<section class="breakdown">
    <h3>${see(v, {}, `<span class="good">${wins(v.external)} of ${count}</span> matchups won ${icon("arrow",20)}`)}</h3>
    <p>Each matchup tests Skarve against another tool on the same task and CPU budget.</p>
    <div class="breakRows">${rows.map(({label,hint,group,rows}) =>
      see(v, {group}, `<span class="rowLabel">${label}<small>${hint}</small></span>
        ${stack(rows,ceiling)}
        <strong>${wins(rows)}<span class="muted"> / ${rows.length}</span></strong>
        ${icon("next")}`, "breakRow")
    ).join("")}</div>
    <div class="endRow">
      ${summaryCount(v,"loss",lossCount(v.external))}
      ${summaryCount(v,"inconclusive",v.external.filter(r=>r.verdict==="inconclusive").length)}
      ${see(v,{group:"excluded"},`${v.exclusions.length} excluded` + icon("next",14))}
    </div>
  </section>`;
}
function stack(rows, total=rows.length) {
  const green = wins(rows), red = lossCount(rows), other = rows.length - green - red;
  return `<span aria-hidden="true" class="stack" style="width:${100*rows.length/total}%">${
    [[green,"green"],[other,"grey"],[red,"coral"]].filter(([n])=>n)
      .map(([n,color])=>`<i class="${color}" style="flex:${n}"></i>`).join("")}</span>`;
}
function exceptionRow(v, group, outcome, count, base, label, detail) {
  return see(v, {group,outcome}, `<strong class="bad">${count}<small> / ${base}</small></strong>
    <span class="rowLabel">${label}<small>${detail}</small></span>${icon("next")}`,"exception");
}
function exceptions(v) {
  const newest = v.id === parentId;
  const rows = [];
  if (!newest) {
    for (const [label, group, source] of [
      ["Direct queries","direct",v.registered.filter(r=>r.target==="skarve")],
      ["Existing SKV queries","skv",v.registered.filter(r=>r.target==="skarve-skv")],
      ["Four calls with setup","specialist",v.specialist]
    ]) {
      if (!source.length) continue;
      const worst = source.filter(r=>r.verdict==="loss").sort((a,b)=>a.ratio-b.ratio)[0];
      const detail = worst ? `Largest gap on ${workload(worst.case)} · ${worst.cpus} CPU${worst.cpus===1?"":"s"} vs ${named(worst.rival)}` :
        "No supported losses";
      rows.push(exceptionRow(v,group,"loss",lossCount(source),source.length,label,detail));
    }
  } else {
    rows.push(
      exceptionRow(v,"paid","slower",slowerCount(v.paid),v.paid.length,"Convert the file first",
        "SKV took over 5% longer with conversion included."),
      exceptionRow(v,"reuse","slower",slowerCount(v.later),v.later.length,"Time only later calls",
        "Skarve took over 5% longer after setup."),
      exceptionRow(v,"internal","loss",lossCount(v.internal),v.internal.length,"Compare two Skarve modes",
        "SKV lost to Direct on 4,096 boxes with 1 CPU.")
    );
  }
  return `<section class="exceptions">
    <h3>${newest ? "Slower timings on 23155a0" : "Where rivals won"}</h3>
    <p>${newest ? "Three examples outside the 302. The first two show typical slowdowns. The third compares Skarve modes." :
      "These losses count in this build’s external matchups. Uncertain results stay separate."}</p>
    <div class="exceptionRows">${rows.join("")}</div>
    <div class="endRow">${newest ?
      see(v,{group:"signals"},"See all slower timings" + icon("arrow")) :
      see(v,{outcome:"loss"},"See external losses" + icon("arrow"))}
    </div></section>`;
}
function evolutionChart(active) {
  return `<section class="trend">
    <div class="panelTitle"><h2>Wins across versions</h2>${link("Compare" + icon("arrow"),route("evolution"))}</div>
    <p>Same 248 Direct and SKV matchups. The 54 four-call tests came later.</p>
    <div class="legend"><span><i class="green"></i>Won</span><span><i class="grey"></i>Uncertain</span>
      <span><i class="coral"></i>Lost</span></div>
    <div class="trendRows">${allStudies.map(v => {
      const won=wins(v.registered), lost=lossCount(v.registered);
      const n=v.registered.length-won-lost;
      return link(`${hash(v.id)} ${stack(v.registered)}
        <span class="tally"><strong>${won} W</strong><span>${n} ?</span><b class="${lost?"":"none"}">${lost} L</b></span>
        ${icon("next",15)}`, route("overview",{},v.id), "trendRow" + (active.id === v.id ? " current" : ""));
    }).join("")}
    ${versions.filter(v=>!v.rows).map(v=>link(
      `${hash(v.id)}<span>${v.targets?"Nine release targets":v.gate?"Brussels recheck":v.layout?"Admin, layouts and HTTP":"Admin spot check only"}</span>${icon("next",15)}`,
      route("results",{},v.id),"trendRow finalRow" + (active.id===v.id?" current":""))).join("")}</div>
  </section>`;
}
function example(v) {
  if (!v.specialist.length) {
    const row = v.external.filter(r=>r.verdict==="loss").sort((a,b)=>a.ratio-b.ratio)[0];
    const current = builds.get(parentId);
    const now = current.registered.find(r=>matches(r,row));
    return `<section class="example">
      <h2>Did this loss persist?</h2>
      <p>${workload(row.case)} · ${row.cpus} CPU${row.cpus===1?"":"s"} · ${named(row.target)} vs ${named(row.rival)}</p>
      <div class="matched">${[[v,row],[current,now]].map(([build,r])=>
        see(build,{group:"registered",case:r.case,cpus:r.cpus,target:r.target,rival:r.rival},
          `${hash(build.id)} ${tag(r)} <strong>${fixed(r.ratio,3)}×</strong> ${icon("next")}`, "matchRow")).join("")}</div>
      <p>Above 1× favors Skarve. Each ratio compares the two tools on one worker. This older loss is still shown under ${hash(v.id)}.</p>
    </section>`;
  }
  const pick = rows => rows.find(r=>r.case==="admin" && r.cpus===1 && r.rival==="terrio-reducer");
  const total = pick(v.specialist), reuse = pick(v.later);
  const pair = {case:"admin",cpus:1,rival:total.rival,target:"plan"};
  return `<section class="example">
    <div class="panelTitle"><h2>Same task, two winners</h2>${hash(v.id)}</div>
    <p>Rwanda admin · 1 CPU · ZonalPlan vs Terrio.ZonalReducer</p>
    <div class="miniTable">
      <div class="miniHead"><span>Time measured</span><span>Skarve</span><span>Terrio</span><span></span></div>
      ${[[total,"Setup + 4 calls","fixed"],[reuse,"One later call","reuse"]].map(([r,label,group]) =>
        see(v,{...pair,group},`<strong>${label}</strong>
          <span class="${r.ratio>1?"best":""}">${ms(r.target_ms)}</span>
          <span class="${r.ratio<1?"best":""}">${ms(r.rival_ms)}</span>${icon("next",15)}`,"miniRow")
      ).join("")}
    </div>
    <p class="takeaway">Skarve finished the whole job first. Once both tools were ready, Terrio handled a typical later call faster.</p>
  </section>`;
}
function overview() {
  const newest = !selected.rows;
  const v = newest ? builds.get(parentId) : selected;
  return `${title("Benchmark overview",link(icon("info") + "How to read this",route("checks",{section:"guide"}),"action help"))}
    ${statusLine(selected)}
    ${selected.layout ? releaseStrip(selected) : ""}
    <div class="panel report">
      <div class="panelTitle band">
        <h2>${newest ? "Latest full benchmark" : "Full benchmark"} ${hash(v.id)}</h2>
        <span>${newest ? "External comparisons · " : ""}9 primary workloads · 1 &amp; 4 CPUs</span>
      </div>
      <div class="split">${breakdown(v)}${exceptions(v)}</div>
    </div>
    <div class="below">${evolutionChart(selected)}${example(v)}</div>`;
}
function matches(a,b) {
  return ["scope","case","cpus","target","rival","panel","clock","horizon","selection"]
    .every(k=>a[k]===b[k]);
}

const verdicts = {
  win:"Win", loss:"Loss", equivalent:"Equivalent", inconclusive:"Uncertain", excluded:"Excluded",
  slower:"Slower >5%", faster:"Faster >5%", close:"Near parity"
};
function tag(r) {
  const iconName = {win:"check", loss:"loss", faster:"up", slower:"down"}[r.outcome];
  return `<span class="tag ${r.outcome}">${iconName ? icon(iconName,14) : ""}${verdicts[r.outcome]}</span>`;
}
function footer(v) {
  return `<span>Independent evaluation · ${hash(v.id)}</span><div>
    ${source(v.report,"Report")} ${source(v.methods,"Methods")}
    ${v.losses ? source(v.losses,"Loss report") : source(folderFor(v)+"pairs.csv","Timing pairs")}
    ${external(root + "/commit/" + v.sha, "Engine commit")}</div>`;
}
function render() {
  const [page, query] = location.hash.slice(1).split("?");
  params = new URLSearchParams(query);
  selected = builds.get(params.get("v")) || builds.get(latest);
  tab = Object.hasOwn(tabs,page) ? page : "overview";
  document.title = `Skarve · ${tabs[tab]} · ${selected.id}`;
  $("nav").innerHTML = Object.entries(tabs).map(([id,name]) =>
    `<a href="${route(id)}" ${tab===id?'aria-current="page"':""}>${name}</a>`).join("");
  $("version").innerHTML = options(selected);
  $("content").innerHTML = ({overview,results,evolution,checks})[tab]();
  $("foot").innerHTML = footer(selected);
  if (tab==="results" && selected.rows) setupResults();
  if (tab==="results" && !selected.rows) {
    if ($("spotExport")) $("spotExport").onclick=exportSpot;
    if (selected.layout) setupRelease();
  }
  if (tab==="evolution") setupHistory();
  if (tab==="checks" && $("readers")) setupReaders();
  $("content").focus({preventScroll:true});
  if (tab==="checks" && params.get("section")==="readers" && $("readers")) {
    $("readers").focus({preventScroll:true});
    $("readers").scrollIntoView();
  } else if (tab==="checks" && params.get("section")==="guide") {
    $("guide").focus({preventScroll:true});
    $("guide").scrollIntoView();
  } else window.scrollTo(0,0);
}
$("version").addEventListener("change", e => {
  const id = e.target.value;
  const keep = {};
  if (tab === "results" && selected.rows && builds.get(id).rows) {
    // Preserve a comparable slice. A scope missing in the new study falls back to its reviewed tests.
    const group = params.get("group") || "external";
    if (available(builds.get(id)).includes(group)) {
      Object.assign(keep,Object.fromEntries(params));
      delete keep.v;
      delete keep.page;
      delete keep.detail;
    }
  }
  if (tab==="results" && selected.layout && builds.get(id).layout) {
    Object.assign(keep,Object.fromEntries(params));
    delete keep.v;
    delete keep.target;
    if (keep.view==="stores" && !builds.get(id).gate) {
      Object.assign(keep,{view:"layout",ref:"rc-skv",raster:"brussels_20_stores"});
    }
  }
  if (tab==="evolution") {
    keep.mode=params.get("mode");
    if (keep.mode==="release") {
      keep.sample=params.get("sample");
      keep.raster=params.get("raster");
      keep.cores=params.get("cores");
    }
    keep.losses=params.get("losses");
  }
  location.hash = route(tab,keep,id);
});
document.querySelector(".skip").addEventListener("click", e => {
  e.preventDefault();
  $("content").focus();
});
window.addEventListener("hashchange",render);
