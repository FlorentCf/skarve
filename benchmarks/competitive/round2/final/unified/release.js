// Release checks have a Skarve baseline. Keep them out of external win counts.
const signedPct = n => (n>0 ? "+" : "") + fixed(n,2) + "%";
const releaseNames = {admin:"Admin · 1 CPU",layout:"SKV layouts",http:"Remote reads"};
const layoutChoices = {
  "rc-skv":"Previous auto · c49fa75", matched:"Same explicit layout", delta128:"Delta 128",
  delta256:"Delta 256", band256:"No predictor · 256", auto:"Explicit auto", "rc-direct":"Direct vs c49fa75",
  all:"All comparisons"
};
const rasterNames = {
  brussels_20_three:"Brussels · 3 km",brussels_20_thirty:"Brussels · 30 km",brussels_20_stores:"Brussels · stores",
  landsat:"Landsat",weather:"Weather",stack:"20-band stack",byte:"Byte",smooth:"Smooth",noise:"Noise"
};
function releaseNote(v) {
  const prior=v.layout.filter(r=>r.reference==="rc-skv" && r.repeat_result==="loss");
  if (v.status==="HOLD" && prior.length) {
    return `Correctness passed. ${prior.length} SKV ${prior.length===1?"query was":"queries were"} still over 5% slower than c49fa75 on repeat.`;
  }
  return v.note;
}
function repeatSummary(v) {
  const rows=v.layout.filter(r=>r.repeat!=null);
  const old=rows.filter(r=>r.reference==="rc-skv" && r.repeat_result==="loss");
  const count=group=>group.filter(r=>r.repeat_result==="loss").length;
  const chosen=rows.filter(r=>r.reference===r.target || r.reference==="auto");
  return `<p>Every initial slowdown above 5% was checked again with 21 fresh process pairs.
    ${count(rows)} of ${rows.length} cleared that threshold with simultaneous confidence on repeat.
    ${count(chosen)} of those were against the same layout.
    ${link("See the repeated comparisons"+icon("arrow"),route("results",{view:"layout",ref:"all",slow:"yes"}))}</p>
    ${old.length ? `<p>${link("Compare defaults on the slower workloads"+icon("arrow"),
         route("results",{view:"layout",ref:"rc-skv",slow:"loss"}))}</p>` : ""}`;
}
function releaseStrip(v) {
  const prior=v.layout.filter(r => r.reference==="rc-skv");
  const clear=Object.values(v.admin).filter(r=>r.excludes_over_5).length;
  const cached=v.remote.cold.filter(r=>r.mode!=="plain");
  const cards=[
    ["admin",clear+" / 3","Admin paths cleared the 5% slowdown check"],
    ["layout",prior.filter(r=>r.ratio>1.05).length+" / "+prior.length,"Paired speedups above 1.05× vs c49fa75"],
    ["http",Math.max(...cached.map(r=>r.open_requests))+" requests","Cached open on COG and SKV"]
  ];
  return `<div class="releaseStrip" aria-label="Latest release measurements">${cards.map(([view,num,description])=>
    link(`<span><small>${releaseNames[view]}</small><strong>${num}</strong>${description}</span>${icon("next")}`,
         route("results",{view}),"releaseLink")).join("")}</div>`;
}
function releaseChecks(v) {
  const count=key=>Object.values(v.remote.formats).reduce((n,f)=>n+f[key],0);
  return [
    ["SKV compatibility",`${v.surface.cross_reads} two-way reads across ${v.surface.rasters} source rasters`],
    ["Default layout","72 combinations of workload, band selection and CPU count"],
    ["Remote changes",`${count("mutation_cases")} mutations and ${count("explicit")} explicit transactions per run`],
    ["Invalid inputs",`${count("rejected_cases")} header and option checks per run`],
    ["Publication audit",`${v.audit.findings} findings in ${fmt(v.audit.locations)} source locations`]
  ];
}
function releaseView() {
  const key=params.get("view");
  return Object.hasOwn(releaseNames,key) ? key : "admin";
}
function releaseResult() {
  const view=releaseView();
  const tabs=Object.entries(releaseNames).map(([k,title])=>
    link(title,route("results",{view:k}),k===view?"active":"")).join("");
  return `<div class="modeBar releaseTabs">${tabs}</div>` +
    (view==="layout" ? layoutView() : view==="http" ? httpView() : spotCheck());
}
function layoutFilters() {
  const choices={
    ref:Object.entries(layoutChoices), raster:[["","All rasters"],...Object.entries(rasterNames)],
    cores:[["","Both budgets"],["1","1 CPU"],["4","4 CPUs"]],
    bands:[["","All selections"],["all","All bands"],["last","Last band"],["first","First bands"],["spread","Spread"]],
    slow:[["","All timings"],["yes","Slower by >5%"],["over","Repeat >5% slower"],
          ["loss","Loss on repeat"],["uncertain","Uncertain repeat"]]
  };
  const labels={ref:"Compare against",raster:"Workload",cores:"Budget",bands:"Bands",slow:"Result"};
  const controls=Object.entries(choices).map(([k,opts])=>{
    const active=opts.some(([v])=>v===params.get(k)) ? params.get(k) : opts[0][0];
    return labelSelect(k,opts,labels[k],active);
  });
  return `<div class="layoutFilters">${controls.join("")}</div>`;
}
function labelResults(element) {
  const grid=element.querySelector(".costGrid");
  if (!grid) return;
  const labels=[...grid.querySelectorAll("thead th")].map(cell=>cell.textContent);
  for (const cell of grid.querySelectorAll("tbody td")) cell.dataset.label=labels[cell.cellIndex];
}
function layoutView() {
  return `${title(`Layout comparison ${hash(latest)}`,
    `<button id="layoutExport" class="btn primary">${icon("download")}Export CSV</button>`)}
    <div class="resultIntro">9 workloads × 4 band selections × 2 CPU budgets · 61 paired rounds per setting</div>
    <div class="panel spot">
      <h2>How did the new default perform?</h2>
      <p>Compare the default with the previous build or a fixed recipe on the same worker.
        Choose “Same explicit layout” to see the cost of letting Skarve pick.
        Direct compares TIFF reads on both builds. Construction time is separate.</p>
      ${layoutFilters()}
      <div id="layoutBody" aria-live="polite"></div>
      <div class="refs">${source(releaseBase+"builds.csv","Build times and bytes")} ${source(releaseBase+"signals.csv","All slower timings")}
        ${source(releaseBase+"LAYOUTS.md","Full layout report")}
        ${link("View last full benchmark" + icon("arrow"),route("overview",{},parentId))}</div>
    </div>`;
}
function paintLayouts() {
  const val=k=>$("f-"+k).value;
  const ref=val("ref"), task=val("raster"), cpu=val("cores"), shape=val("bands");
  const slow=val("slow");
  const filtered=selected.layout.filter(r=>{
    const against=ref==="all" || (ref==="matched" ? r.target!=="direct" && r.reference===r.target : r.reference===ref);
    return against && (!task || task===r.case) && (!cpu || +cpu===r.cpus) && (!shape || shape===r.shape);
  }).sort((a,b)=>a.ratio-b.ratio);
  const rows=filtered.filter(r=>{
    if (slow==="over") return r.repeat>5;
    if (slow==="loss") return r.repeat_result==="loss";
    if (slow==="uncertain") return r.repeat_result==="inconclusive";
    return !slow || r.ratio<20/21;
  });
  if (slow && slow!=="yes") rows.sort((a,b)=>b.repeat-a.repeat);
  const cells=rows.map(r=>{
    const direction=r.ratio<20/21?"downside":r.ratio>1.05?"upside":"";
    const reference=r.reference==="rc-direct"?"c49fa75":layoutChoices[r.reference];
    const current=r.target==="direct"?"Direct":layoutChoices[r.target];
    const build=r.target==="direct" ? "No conversion" :
      `Build · ${ms(r.default_build_ms)} vs ${ms(r.reference_build_ms)} · ${fixed(r.bytes/1048576)} vs ${fixed(r.reference_bytes/1048576)} MiB`;
    return `<tr>
      <th scope="row">${rasterNames[r.case]}<small>${r.shape} · ${r.cpus} CPU${r.cpus===1?"":"s"}</small></th>
      <td>${current}<small>vs ${reference}</small></td>
      <td>${ms(r.default_ms,4)}<small>vs ${ms(r.reference_ms,4)}</small></td>
      <td class="${direction}">${signedPct(r.change_pct)}<small>${fixed(r.ratio,3)}×</small></td>
      <td>${verdicts[r.result]}<small>${fixed(r.lower,3)}–${fixed(r.upper,3)}×</small></td>
      <td class="${r.repeat_result==="loss"?"downside":""}">${r.repeat==null?"—":`<strong>${signedPct(r.repeat)}</strong><small>${verdicts[r.repeat_result]}</small>`}</td>
      <td><details><summary>Details</summary>${build}<br>${runLink(r.run)}${r.repeat_run?`<br>Repeat · ${ms(r.repeat_ms,4)} vs ${ms(r.repeat_reference_ms,4)}<br>${fixed(r.repeat_low,3)}–${fixed(r.repeat_high,3)}×<br>${runLink(r.repeat_run)}`:""}</details></td>
    </tr>`;
  }).join("");
  $("layoutBody").innerHTML=`<p class="layoutCount"><strong>${rows.length} shown</strong> · ${filtered.filter(r=>r.ratio<20/21).length} of ${filtered.length} slower by &gt;5% · ${filtered.filter(r=>r.result==="loss").length} initial losses · ${filtered.filter(r=>r.repeat_result==="loss").length} losses on repeat</p>
    <p>Positive means slower. Red marks an initial slowdown over 5% or a confirmed loss on repeat.
      These tests are separate from the 302 wins.</p>
    <details class="reading"><summary>How to read a repeat</summary>
      <p>Every initial slowdown above 5% was checked again with 21 fresh process pairs. Each launch counts once.
        A loss requires the full simultaneous interval below 20/21×. A dash means no repeat was needed.
        Select Details for the times on each worker.</p></details>
    ${cells?`<div class="matrixScroll costGrid" tabindex="0" role="region" aria-label="Layout query times">
      <table><thead><tr><th>Workload</th><th>Method</th><th>Query time</th><th>Change</th><th>Initial result</th><th>Repeat</th><th>Build &amp; run</th></tr></thead>
      <tbody>${cells}</tbody></table></div>`:"<p>No measurements match these settings.</p>"}`;
  labelResults($("layoutBody"));
  $("layoutExport").disabled=!rows.length;
  $("layoutExport").onclick=()=>downloadCSV(rows.map(r=>({candidate:selected.sha,...r})),
    ["candidate","panel","case","shape","cpus","target","reference","default_ms","reference_ms","ratio",
     "lower","upper","change_pct","result","default_build_ms","reference_build_ms","bytes","reference_bytes","run","repeat","repeat_result","repeat_low","repeat_high","repeat_run","repeat_ms","repeat_reference_ms","launches_over_5"],
    latest+"-layouts");
  const state={view:"layout",ref,raster:task,cores:cpu,bands:shape,slow};
  const url=route("results",state);
  if(location.hash!==url) history.replaceState(null,"",url);
}

function httpView() {
  return `${title(`Remote reads ${hash(latest)}`,
    `<button id="httpExport" class="btn primary">${icon("download")}Export CSV</button>`)}
    <div class="resultIntro">20-band COG and SKV · 512 × 512 pixels · simulated 12 ms per HTTP response</div>
    <div class="panel spot">
      <h2>Which requests disappear?</h2>
      <p>With a saved header, opening the file took zero requests. Reading uncached pixels still contacted the server.
        By default Skarve also checked the version at the end of the first query.</p>
      <div class="layoutFilters httpFilters">
        ${labelSelect("trial",[["remote","Corrected run"],["first","First run"]],"Study","remote")}
        ${labelSelect("url",[["signed","Signed URL"],["plain","Plain URL"]],"Address","signed")}
      </div>
      <div id="httpBody" aria-live="polite"></div>
      <p>Use immutable mode only for content that cannot change. A fully cached answer can otherwise be stale.
        Each uncached read still requires the matching ETag. Explicit transactions recheck with the server.</p>
      <p>The first study compared ETag bytes with text in its independent parser. The corrected run repeated the tests and added changes between warm queries.</p>
      <div class="refs">${source(releaseBase+"REMOTE.md","HTTP evidence")} ${source(releaseBase+"RECHECK.md","Parser correction")}</div>
    </div>`;
}
function paintHttp() {
  const run=selected[$("f-trial").value];
  const rows=run.cold.filter(r=>r.signed===($("f-url").value==="signed"));
  const names={plain:"No cache",cache:"Saved header",immutable:"Header + immutable"};
  $("httpBody").innerHTML=`<div class="matrixScroll costGrid" tabindex="0" role="region" aria-label="HTTP traffic">
    <table><thead><tr><th>Source</th><th>Open</th><th>Data GETs</th><th>Final probe</th><th>Repeat</th><th>Open + query</th></tr></thead>
    <tbody>${rows.map(r=>`<tr>
      <th scope="row">${r.kind==="geotiff"?"COG":"SKV"}<small>${names[r.mode]}</small></th>
      <td>${r.open_requests}</td><td>${r.payload_gets}</td><td>${r.verification}</td><td>${r.repeat_requests}</td>
      <td>${ms(r.total_ms)}</td></tr>`).join("")}</tbody></table></div>
    <p>Median requests and time over five cold starts. Repeat counts a second query on the same handle. ${runLink(run.source)}</p>`;
  labelResults($("httpBody"));
  $("httpExport").onclick=()=>downloadCSV(rows.map(r=>({candidate:selected.sha,run:run.source,...r})),
    ["candidate","run","kind","signed","mode","n","open_requests","payload_gets","verification",
     "query_requests","repeat_requests","open_ms","query_ms","total_ms"], latest+"-http");
}
function setupRelease() {
  if (releaseView()==="layout") {
    document.querySelectorAll(".layoutFilters select").forEach(el=>el.onchange=paintLayouts);
    paintLayouts();
  }
  if (releaseView()==="http") {
    $("f-trial").onchange=$("f-url").onchange=paintHttp;
    paintHttp();
  }
}
