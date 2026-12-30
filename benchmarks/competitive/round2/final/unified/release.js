// Release checks have a Skarve baseline. Keep them out of external win counts.
const signedPct = n => (n>0 ? "+" : "") + fixed(n,2) + "%";
const releaseNames = {stores:"Brussels stores",admin:"Admin · 1 CPU",layout:"SKV layouts",http:"Remote reads"};
const layoutChoices = {
  "rc-skv":"Previous auto · c49fa75", matched:"Same explicit layout", delta128:"Delta 128",
  delta256:"Delta 256", band256:"No predictor · 256", auto:"Explicit auto", "rc-direct":"Direct vs c49fa75",
  all:"All comparisons"
};
const rasterNames = {
  brussels_20_three:"Brussels · 3 km",brussels_20_thirty:"Brussels · 30 km",brussels_20_stores:"Brussels · stores",
  landsat:"Landsat",weather:"Weather",stack:"20-band stack",byte:"Byte",smooth:"Smooth",noise:"Noise"
};
const bothLost = r => r.extra_a_result==="loss" && r.extra_b_result==="loss";
const regression = r => r.reference.startsWith("rc-") && (r.repeat_result==="loss" || bothLost(r));
function regressionLink(v) {
  const count=v.layout.filter(regression).length;
  return count ? link("See "+count+" slower "+(count===1?"setting":"settings")+icon("arrow"),
         route("results",{view:"layout",ref:"all",slow:"regressions"},v.id)) : "";
}
function releaseNote(v) {
  if (v.gate) {
    const losses=v.layout.filter(regression);
    const direct=losses.filter(r=>r.target==="direct").length;
    const result=losses.length
      ? `${direct} Direct and ${losses.length-direct} SKV settings were over 5% slower than c49fa75.`
      : "No confirmed losses against c49fa75 in the repeat tests.";
    return `${v.gate.cleared} of 4 Brussels checks cleared the 5% margin. ${result}`;
  }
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
  const alternatives=rows.filter(r=>!r.reference.startsWith("rc-") && !chosen.includes(r));
  return `${v.gate ? `<p>${link("Inspect all three workers" + icon("arrow"),route("results",{view:"stores"}))}</p>
    <p>The last band on one CPU remains unresolved. One worker exceeded +5% and the combined interval also crossed that limit.
    This check is separate from confirmed losses. ${source(folderFor(v)+"LOSSES.md","Loss ledger")}</p>
    <p>Two additional workers repeated 24 Direct settings each. Both confirmed a loss in ${v.screen.both} settings.
    A loss against c49fa75 on the main repeat or on both extra workers holds the release. Each setting counts once.
    ${regressionLink(v)}</p>` : ""}
    <p>${rows.length} comparisons had 21 fresh process pairs each, including every initial slowdown above 5%.
    The main repeat confirmed ${count(rows)} losses. Of these, ${count(rows)-count(chosen)-count(alternatives)} were against c49fa75,
    ${count(chosen)} against the same layout and ${count(alternatives)} against a different storage choice on the same build.
    ${link("See the repeated comparisons"+icon("arrow"),route("results",{view:"layout",ref:"all",slow:"repeated"}))}</p>
    ${old.length ? `<p>${link("Compare defaults on the slower workloads"+icon("arrow"),
         route("results",{view:"layout",ref:"rc-skv",slow:"loss"}))}</p>` : ""}`;
}
function releaseStrip(v) {
  const prior=v.layout.filter(r => r.reference==="rc-skv");
  const clear=Object.values(v.admin).filter(r=>r.excludes_over_5).length;
  const cached=v.remote.cold.filter(r=>r.mode!=="plain");
  const cards=[
    ["admin",clear+" / 3","Admin paths cleared the 5% slowdown check"],
    v.gate ? ["layout",prior.filter(r=>r.repeat_result==="win").length+" / "+prior.length,"Confirmed SKV wins vs c49fa75 on repeat"] :
      ["layout",prior.filter(r=>r.ratio>1.05).length+" / "+prior.length,"Initial speedups above 1.05× vs c49fa75"],
    ["http",Math.max(...cached.map(r=>r.open_requests))+" requests","Cached open on COG and SKV"]
  ];
  if (v.gate) cards.unshift(["stores",v.gate.cleared+" / 4","Previous regressions cleared vs c49fa75"]);
  return `<div class="releaseStrip${v.gate?" currentGate":""}" aria-label="Release measurements">${cards.map(([view,num,description])=>
    link(`<span><small>${releaseNames[view]}</small><strong>${num}</strong>${description}</span>${icon("next")}`,
         route("results",{view}),"releaseLink")).join("")}</div>`;
}
function releaseChecks(v) {
  const count=key=>Object.values(v.remote.formats).reduce((n,f)=>n+f[key],0);
  return [
    ...(v.local ? [
      ["Local file changes",`${v.local.current.mutations} changes refused, ${v.local.current.callbacks} writes during callbacks caught by the final check`],
      ["Local grid answers",`${fmt(v.local.numeric.slots_per_version)} values checked per version`],
      ["Python and Node",`${v.bindings.current.blocked} changed-file queries blocked, including ${v.bindings.current.transactions} Node transactions`]
    ] : []),
    ["SKV compatibility",`${v.surface.cross_reads} two-way reads across ${v.surface.rasters} source rasters`],
    ["Default layout","72 combinations of workload, band selection and CPU count"],
    ["Remote changes",`${count("mutation_cases")} mutations and ${count("explicit")} explicit transactions per run`],
    ["Invalid inputs",`${count("rejected_cases")} header and option checks per run`],
    ["Publication audit",`${v.audit.findings} findings in ${fmt(v.audit.locations)} source locations`]
  ];
}
function releaseView() {
  const key=params.get("view");
  return Object.hasOwn(releaseNames,key) && (key!=="stores" || selected.gate) ? key : selected.gate ? "stores" : "admin";
}
function releaseResult() {
  const view=releaseView();
  const tabs=Object.entries(releaseNames).filter(([k])=>k!=="stores" || selected.gate).map(([k,title])=>
    link(title,route("results",{view:k}),k===view?"active":"")).join("");
  return `<div class="modeBar releaseTabs">${tabs}</div>` +
    (view==="stores" ? storeView() : view==="layout" ? layoutView() : view==="http" ? httpView() : spotCheck());
}
function layoutFilters() {
  const choices={
    ref:Object.entries(layoutChoices), raster:[["","All rasters"],...Object.entries(rasterNames)],
    cores:[["","Both budgets"],["1","1 CPU"],["4","4 CPUs"]],
    bands:[["","All selections"],["all","All bands"],["last","Last band"],["first","First bands"],["spread","Spread"]],
    slow:[["","All timings"],["yes","Initial >5% slower"],["repeated","All repeats"],["over","Repeat >5% slower"],
          ["loss","Loss on main repeat"],["regressions","Confirmed vs c49fa75"],["uncertain","Uncertain repeat"]]
  };
  if (selected.screen) choices.slow.push(["extra","Two extra workers"],["both","Loss on both extra workers"]);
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
  return `${title(`Layout comparison ${hash(selected.id)}`,
    `<button id="layoutExport" class="btn primary">${icon("download")}Export CSV</button>`)}
    <div class="resultIntro">9 workloads × 4 band selections × 2 CPU budgets · 61 paired rounds per setting</div>
    <div class="panel spot">
      <h2>How did the new default perform?</h2>
      <p>Compare the default with the previous build or a fixed recipe on the same worker.
        Choose “Same explicit layout” to see the cost of letting Skarve pick.
        Direct compares TIFF reads on both builds. Construction time is separate.</p>
      ${selected.screen ? `<p>Two extra workers checked all 24 Direct settings on the held-out rasters.
        ${link("See the paired results"+icon("arrow"),route("results",{view:"layout",ref:"rc-direct",slow:"extra"}))}</p>` : ""}
      ${layoutFilters()}
      <div id="layoutBody" aria-live="polite"></div>
      <div class="refs">${source(folderFor(selected)+"builds.csv","Build times and bytes")} ${source(folderFor(selected)+"signals.csv","All repeat timings")}
        ${source(folderFor(selected)+"LAYOUTS.md","Full layout report")}
        ${selected.screen ? source(folderFor(selected)+"DIRECT_RESULTS.md","Extra Direct checks") : ""}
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
    if (slow==="extra") return Boolean(r.extra_a_run);
    if (slow==="both") return bothLost(r);
    if (slow==="regressions") return regression(r);
    if (slow==="repeated") return r.repeat!=null;
    if (slow==="over") return r.repeat>5;
    if (slow==="loss") return r.repeat_result==="loss";
    if (slow==="uncertain") return r.repeat_result==="inconclusive";
    return !slow || r.ratio<20/21;
  });
  if (slow && slow!=="yes") rows.sort((a,b)=>
    (b.repeat??b.extra_a_change_pct??b.change_pct)-(a.repeat??a.extra_a_change_pct??a.change_pct));
  const cells=rows.map(r=>{
    const direction=r.ratio<20/21?"downside":r.ratio>1.05?"upside":"";
    const reference=r.reference==="rc-direct"?"c49fa75":layoutChoices[r.reference];
    const current=r.target==="direct"?"Direct":layoutChoices[r.target];
    const other=["a","b","c","d"].filter(k=>r["extra_"+k+"_run"]).map(k=>{
      const get=field=>r["extra_"+k+"_"+field];
      return `<br>Extra ${k.toUpperCase()} · ${ms(get("current_ms"),4)} vs ${ms(get("reference_ms"),4)}
        <br>${signedPct(get("change_pct"))} · ${verdicts[get("result")]}
        <br>${fixed(get("lower"),3)}–${fixed(get("upper"),3)}×<br>${runLink(get("run"))}`;
    }).join("");
    const note=r.extra_a_run ? `<small class="${bothLost(r)?"downside":""}">Extra A / B<br>${signedPct(r.extra_a_change_pct)} / ${signedPct(r.extra_b_change_pct)}${bothLost(r)?"<br>Loss on both":""}</small>` : "";
    const bandList=r.shape==="all" && r.bands.length>1 ? "1–"+r.bands.length : r.bands.join(", ");
    const build=r.target==="direct" ? "No conversion" :
      `Build · ${ms(r.default_build_ms)} vs ${ms(r.reference_build_ms)} · ${fixed(r.bytes/1048576)} vs ${fixed(r.reference_bytes/1048576)} MiB`;
    return `<tr>
      <th scope="row">${rasterNames[r.case]}<small>${r.shape} · ${r.cpus} CPU${r.cpus===1?"":"s"}</small></th>
      <td>${current}<small>vs ${reference}</small></td>
      <td>${ms(r.default_ms,4)}<small>vs ${ms(r.reference_ms,4)}</small></td>
      <td class="${direction}">${signedPct(r.change_pct)}<small>${fixed(r.ratio,3)}×</small></td>
      <td>${verdicts[r.result]}<small>${fixed(r.lower,3)}–${fixed(r.upper,3)}×</small></td>
      <td class="${r.repeat_result==="loss"?"downside":""}">${r.repeat==null?"—":`<strong>${signedPct(r.repeat)}</strong><small>${verdicts[r.repeat_result]}</small>`}${note}</td>
      <td><details><summary>Details</summary>Bands · ${bandList}<br>${build}<br>${runLink(r.run)}${r.repeat_run?`<br>Repeat · ${ms(r.repeat_ms,4)} vs ${ms(r.repeat_reference_ms,4)}<br>${fixed(r.repeat_low,3)}–${fixed(r.repeat_high,3)}×<br>${runLink(r.repeat_run)}`:""}${other}</details></td>
    </tr>`;
  }).join("");
  $("layoutBody").innerHTML=`<p class="layoutCount"><strong>${rows.length} shown</strong> · ${filtered.filter(r=>r.ratio<20/21).length} of ${filtered.length} slower by &gt;5% · ${filtered.filter(r=>r.result==="loss").length} initial losses · ${filtered.filter(r=>r.repeat_result==="loss").length} losses on main repeat</p>
    <p>Positive means slower. Red in Change marks a first estimate over 5% slower. Red in Repeat means a confirmed loss.
      ${ref==="rc-skv" || ref==="rc-direct" ? "The opponent here is Skarve c49fa75." : "These comparisons include different Skarve settings."}
      The 302 wins were against other tools on 23155a0.</p>
    <details class="reading"><summary>How to read a repeat</summary>
      <p>Every initial slowdown above 5% was checked again with 21 fresh process pairs. Each launch counts once.
        A loss requires the full simultaneous interval below 20/21×. A dash means this row was outside the repeat selection.
        Select Details for the times on each worker.</p></details>
    ${rows.some(r=>r.extra_a_run)?`<p>Extra A and B show changes on two more workers. ${rows.filter(bothLost).length} settings shown had a confirmed loss on both. The repeat column reports the main repeat separately.</p>`:""}
    ${rows.some(r=>r.extra_c_run)?`<p>Open Details for the two later checks C and D. They show how results varied on new workers.
      ${source(folderFor(selected)+"PORTABILITY.md","Full comparison")}</p>`:""}
    ${cells?`<div class="matrixScroll costGrid" tabindex="0" role="region" aria-label="Layout query times">
      <table><thead><tr><th>Workload</th><th>Method</th><th>Query time</th><th>Change</th><th>Initial result</th><th>Repeat</th><th>Build &amp; run</th></tr></thead>
      <tbody>${cells}</tbody></table></div>`:"<p>No measurements match these settings.</p>"}`;
  labelResults($("layoutBody"));
  $("layoutExport").disabled=!rows.length;
  $("layoutExport").onclick=()=>downloadCSV(rows.map(r=>({candidate:selected.sha,...r})),
    ["candidate","panel","case","shape","bands","cpus","target","reference","default_ms","reference_ms","ratio",
     "lower","upper","change_pct","result","default_build_ms","reference_build_ms","bytes","reference_bytes","run","repeat","repeat_result","repeat_low","repeat_high","repeat_run","repeat_ms","repeat_reference_ms","launches_over_5",
     ...["a","b","c","d"].filter(k=>rows.some(r=>r["extra_"+k+"_run"])).flatMap(k=>
       ["run","change_pct","current_ms","reference_ms","lower","upper","result"].map(f=>"extra_"+k+"_"+f))],
    selected.id+"-layouts");
  const state={view:"layout",ref,raster:task,cores:cpu,bands:shape,slow};
  const url=route("results",state);
  if(location.hash!==url) history.replaceState(null,"",url);
}

function httpView() {
  return `${title(`Remote reads ${hash(selected.id)}`,
    `<button id="httpExport" class="btn primary">${icon("download")}Export CSV</button>`)}
    <div class="resultIntro">20-band COG and SKV · 512 × 512 pixels · simulated 12 ms per HTTP response</div>
    <div class="panel spot">
      <h2>Which requests disappear?</h2>
      <p>With a saved header, opening the file took zero requests. Reading uncached pixels still contacted the server.
        By default Skarve also checked the version at the end of the first query.</p>
      <div class="layoutFilters httpFilters">
        ${selected.first ? labelSelect("trial",[["remote","Corrected run"],["first","First run"]],"Study","remote") : ""}
        ${labelSelect("url",[["signed","Signed URL"],["plain","Plain URL"]],"Address","signed")}
      </div>
      <div id="httpBody" aria-live="polite"></div>
      <p>Use immutable mode only for content that cannot change. A fully cached answer can otherwise be stale.
        Each uncached read still requires the matching ETag. Explicit transactions recheck with the server.</p>
      ${selected.first ? `<p>The first study compared ETag bytes with text in its independent parser. The corrected run repeated the tests and added changes between warm queries.</p>` : ""}
      <div class="refs">${source(folderFor(selected)+"REMOTE.md","HTTP evidence")} ${source(releaseBase+"RECHECK.md","Parser correction")}</div>
    </div>`;
}
function paintHttp() {
  const run=selected[$("f-trial")?.value || "remote"];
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
     "query_requests","repeat_requests","open_ms","query_ms","total_ms"], selected.id+"-http");
}
function setupRelease() {
  if (releaseView()==="stores") setupStores();
  if (releaseView()==="layout") {
    document.querySelectorAll(".layoutFilters select").forEach(el=>el.onchange=paintLayouts);
    paintLayouts();
  }
  if (releaseView()==="http") {
    if ($("f-trial")) $("f-trial").onchange=paintHttp;
    $("f-url").onchange=paintHttp;
    paintHttp();
  }
}

const storeBands={last:"Last band",first:"First four",spread:"Spread",all:"All 20 bands"};
const storeMatch = (r,v) => v.layout.find(b=>b.case===r.case && b.shape===r.shape &&
  b.cpus===r.cpus && b.reference==="rc-skv");
function storeView() {
  const g=selected.gate;
  return `${title(`Brussels stores ${hash(selected.id)}`,
    `<button id="storeExport" class="btn primary">${icon("download")}Export CSV</button>`)}
    <div class="resultIntro">256 areas · 20 bands · existing SKV · 3 workers × 21 process pairs</div>
    <div class="panel spot" id="storePanel">
      <div class="panelTitle"><h2>${g.cleared} of 4 previous regressions cleared</h2>
        <span class="badge ${g.cleared===4?"go":"hold"}">5% margin</span></div>
      <p>Each build ran against ${hash("c49fa75")} on the same machine as its baseline.
        Negative means faster. A pass rules out a slowdown above 5% for this check.
        All-band queries are extra controls.</p>
      <div class="matrixScroll costGrid" role="region" aria-label="Brussels store checks" tabindex="0">
        <table><thead><tr><th>Bands and CPU</th><th>6f90496 repeat</th><th>${selected.id} repeat</th>
          <th>Interval</th><th>5% check</th><th>Paired timings</th></tr></thead>
          <tbody>${g.rows.map(r=>{
            const old=storeMatch(r,db.previous);
            const ref=storeMatch(r,selected);
            const label=storeBands[r.shape]+" · "+r.cpus+" CPU"+(r.cpus===1?"":"s");
            const change=v=>signedPct((1/v-1)*100);
            return `<tr>
              <th scope="row">${label}<small>${r.primary?"Release check":"Control"}</small></th>
              <td class="${old.repeat_result==="loss"?"downside":""}">${old.repeat!=null?signedPct(old.repeat):"—"}
                <small>${old.repeat!=null?"21 pairs":"No repeat"}</small></td>
              <td class="${r.result==="win"?"upside":r.result==="loss"?"downside":""}">${signedPct(r.change_pct)}
                <small>${r.over} of 63 over +5%</small></td>
              <td>${change(r.upper)} to ${change(r.lower)}</td>
              <td><span class="badge ${r.cleared?"go":"hold"}">${r.cleared?"Pass":"Open"}</span></td>
              <td><details><summary>3 workers</summary>
                <p>${selected.id} vs c49fa75</p>
                ${r.workers.map(w=>`<p>${runLink(w.run)}<br>${ms(w.current_ms,4)} vs ${ms(w.reference_ms,4)}
                  <br><strong>${signedPct(w.change_pct)}</strong></p>`).join("")}
                ${link(`First pass ${signedPct(ref.change_pct)}`,
                  route("results",{view:"layout",raster:r.case,bands:r.shape,cores:r.cpus}))}
              </details></td>
            </tr>`;
          }).join("")}</tbody>
        </table>
      </div>
      <p>${g.cleared===3 ? "The last band on one CPU stays open. One worker exceeded +5% and the combined interval crossed +5%. This is separate from the confirmed losses. " : ""}The 63 process pairs each contribute one paired ratio from nine rounds. Times stay separate by worker.
        The interval accounts for four release checks. Every worker’s median must also clear the margin.</p>
      <section id="launchPanel" aria-labelledby="launchTitle">
        <h3 id="launchTitle">Did the result vary between starts?</h3>
        <div class="launchControls">
          ${labelSelect("store",g.rows.map((r,i)=>[String(i),storeBands[r.shape]+" · "+r.cpus+" CPU"+(r.cpus===1?"":"s")]),"Band selection and CPU count","0")}
          <button id="launchExport" class="btn">${icon("download")}63 launch pairs</button>
        </div>
        <p>Each bar shows one fresh start, in run order. Below zero is faster. Red bars cross the +5% line.
          Select a bar for the time medians, CPU use and logical bytes. The paired change uses the median of nine ratios.</p>
        <div id="launchPlot"></div>
        <div id="startReading" aria-live="polite"></div>
      </section>
      <div class="refs">${regressionLink(selected)}${source(folderFor(selected)+"LAYOUTS.md","Full results")}
        ${link("View the earlier losses"+icon("arrow"),route("results",{view:"layout",ref:"rc-skv",slow:"loss"},short(db.previous.sha)))}
        ${link("Check all 72 settings"+icon("arrow"),route("results",{view:"layout"}))}
        ${link("Chart both releases"+icon("arrow"),route("evolution",{mode:"release",raster:"brussels_20_stores",sample:"fresh"}))}</div>
    </div>`;
}
function setupStores() {
  labelResults($("storePanel"));
  const rows=selected.gate.rows.flatMap(r=>r.workers.map(w=>({
    candidate:selected.sha,baseline:selected.parent,shape:r.shape,cpus:r.cpus,primary:r.primary,
    cleared:r.cleared,combined_change_pct:r.change_pct,combined_low_pct:(1/r.upper-1)*100,
    combined_high_pct:(1/r.lower-1)*100,...w
  })));
  $("storeExport").onclick=()=>downloadCSV(rows,Object.keys(rows[0]),selected.id+"-stores");
  $("f-store").onchange=paintStarts;
  paintStarts();
}

function paintStarts() {
  const setting=selected.gate.rows[+$("f-store").value];
  const samples=setting.samples.map(r=>({...r,change_pct:100*(1/r.ratio-1)}));
  const values=samples.map(r=>r.change_pct);
  const low=Math.floor(Math.min(-5,...values)/5)*5;
  const high=Math.ceil(Math.max(10,...values)/5)*5;
  const y=p=>100*(high-p)/(high-low);
  const plot=$("launchPlot");
  const description=r=>`Run ${r.run}, start ${r.launch+1}, ${signedPct(r.change_pct)}`;
  plot.innerHTML=setting.workers.map(w=>`<div class="launchGroup">
    <div class="launchName">${runLink(w.run)}<span>${signedPct(w.change_pct)} median</span>
      <span>${w.over} of 21 over +5%</span></div>
    <div class="launchScale" aria-hidden="true"><span>+${high}%</span><span>${low}%</span></div>
    <div class="launchBars" style="--base:${y(0)}%;--threshold:${y(5)}%">
      ${samples.map((r,i)=>{
        if (r.run!==w.run) return "";
        const height=Math.abs(y(0)-y(r.change_pct));
        const color=r.ratio<20/21?"red":r.ratio>1?"green":"quiet";
        const text=description(r);
        return `<button title="${text}" aria-label="${text}" data-start="${i}" tabindex="-1"
          style="--color:var(--${color});--y:${Math.min(y(0),y(r.change_pct))}%;--size:${height}%"></button>`;
      }).join("")}
    </div>
  </div>`).join("");
  const pick=i=>{
    const r=samples[i];
    for (const btn of plot.querySelectorAll("button")) {
      const current=+btn.dataset.start===i;
      btn.tabIndex=current?0:-1;
      btn.setAttribute("aria-pressed",String(current));
    }
    $("startReading").innerHTML=`<strong>${description(r)}</strong>
      <span>${ms(r.current_ms,4)} vs ${ms(r.reference_ms,4)} · ${r.first==="default"?selected.id:"c49fa75"} started first</span>
      <span>CPU · ${ms(r.current_cpu_ms,3)} vs ${ms(r.reference_cpu_ms,3)}</span>
      <span>Logical bytes · ${fmt(r.current_logical_read)} vs ${fmt(r.reference_logical_read)}</span>`;
  };
  const buttons=plot.querySelectorAll("button");
  const offsets={ArrowLeft:-1,ArrowRight:1,ArrowUp:-21,ArrowDown:21};
  for (const [i,btn] of buttons.entries()) {
    btn.onclick=()=>pick(i);
    btn.onkeydown=e=>{
      if (!Object.hasOwn(offsets,e.key)) return;
      e.preventDefault();
      const next=Math.min(samples.length-1,Math.max(0,i+offsets[e.key]));
      pick(next);
      buttons[next].focus();
    };
  }
  pick(0);
  $("launchExport").onclick=()=>{
    const rows=samples.map(r=>({candidate:selected.sha,baseline:selected.parent,shape:setting.shape,
      cpus:setting.cpus,...r,start:r.launch+1}));
    downloadCSV(rows,Object.keys(rows[0]),selected.id+"-starts-"+setting.shape+"-"+setting.cpus);
  };
}
