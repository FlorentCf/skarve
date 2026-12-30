const filters = {
  external:["External matchups","All eligible registered and four-call comparisons against other tools."],
  registered:["Direct + existing SKV","Nine primary workloads at 1 and 4 CPUs. The SKV file already exists."],
  direct:["Direct","Read the original TIFF and return the results."],
  skv:["Existing SKV","Read a previously converted raster and return the results."],
  specialist:["Four calls with setup","Build the plan, return four results, then clean up."],
  fixed:["Fixed zones","Setup and four calls with the same zones."],
  arrivals:["New layers","Setup and four new raster layers arriving one at a time."],
  internal:["SKV vs Direct","Two Skarve modes on the same task. Conversion was already paid."],
  excluded:["Excluded matchups","Terra uses a different area rule. Cogzilla could not read the Landsat request within its block limit."],
  paid:["Convert the file first","Charge one median SKV conversion plus the first query against another tool."],
  reuse:["Later calls only","Compare ZonalPlan on TIFF with other tools after setup. Each round uses the middle time of calls 2 through 4."],
  signals:["All slower timings","Every paired median over 5% slower, including repeated views of the same trials. These rows overlap."],
  diagnostic:["Additional timings","Other timings include setup costs, reuse and alternate methods. Several rows can describe one trial."],
  all:["All comparisons","The same work can appear at several timings. Count formal matchups separately."]
};

const membership = {
  external:externalTest,
  registered:r=>registered(r) && eligible(r),
  direct:r=>groupOf(r)==="direct" && eligible(r),
  skv:r=>groupOf(r)==="skv" && eligible(r),
  specialist, fixed:r=>groupOf(r)==="fixed", arrivals:r=>groupOf(r)==="arrivals",
  internal, excluded:r=>r.formal && !eligible(r), paid, reuse:later,
  signals:r=>r.slower, diagnostic:r=>!r.formal, all:()=>true
};
const dimensions = {
  outcome:["Result",v=>verdicts[v]], case:["Workload",workload],
  cpus:["CPUs",v=>String(v)], target:["Skarve mode",named], rival:["Opponent",named],
  kind:["Against",named], panel:["Test",named], clock:["Timing",named],
  horizon:["Call or layer",v=>+v===0 ? "No call number" : v],
  selection:["Band selection",v=>v==="all" ? "All bands" : v],
  scope:["Source",v=>({registered:"Registered",specialist:"Four calls",conversion:"Conversion",
    admin:"Admin retest",pointwise:"Other tests"})[v]]
};
const perPage=14;
function available(v) {
  return Object.keys(filters).filter(k=>v.rows.some(membership[k]));
}
function groupText(key) {
  if (selected.folder.startsWith("data/")) {
    if (key==="signals") return "Slower registered timings";
    if (key==="all") return "All registered decisions";
  }
  return filters[key][0];
}
function labelSelect(field, opts, label, active) {
  return `<label class="field" for="f-${field}"><span>${label}</span>
    <select id="f-${field}" name="${field}">${opts.map(([v,name])=>choice(v,name,active)).join("")}</select></label>`;
}
function sortedOptions(rows,key,name) {
  const values = [...new Set(rows.map(r=>r[key]))].filter(v=>v!==null && v!=="");
  values.sort((a,b)=>String(name(a)).localeCompare(String(name(b)),"en",{numeric:true}));
  return values.map(v=>[v,name(v)]);
}
function results() {
  if (!selected.rows) return selected.id===latest ? releaseResult() : spotCheck();
  return `${title(`Comparison results ${hash(selected.id)}`,
    `<button class="btn primary" id="export">${icon("download")}Export CSV</button>`)}
    <div class="resultIntro">${selected.id===parentId ?
      `Latest full study. ${link(hash(latest) + " has a separate release check" + icon("arrow"),route("results",{},latest))}` :
      `Historical study. ${link("View the latest full study" + icon("arrow"),route("results",{},parentId))}`}
    </div>
    <section class="panel controls" aria-label="Filter results">
      <div class="controlsTop">
        ${labelSelect("group",available(selected).map(k=>[k,groupText(k)]),"Comparison",params.get("group"))}
        <p id="scope"></p>
        <button id="reset" class="btn">Reset filters</button>
      </div>
      <div id="options"></div>
    </section>
    <div class="rowCount">
      <span role="status" id="count"></span>
      <label class="sort">Sort by <select id="sort">
        ${[["study","Study order"],["ratio","Lowest ratio"],["reverse","Highest ratio"],["case","Workload"],["rival","Opponent"]]
          .map(([k,label])=>choice(k,label,params.get("sort"))).join("")}</select></label>
    </div>
    <div class="panel tableBox" id="table"></div>
    <div class="finePrint" id="note"></div>`;
}
function clockName(r) {
  if (r.scope==="conversion") return "First use";
  if (r.scope==="registered") return "Query";
  if (r.scope==="specialist") return "Setup + 4 calls";
  if (r.clock==="total" && r.panel==="bundle") return "4 layers together";
  if (r.clock==="increment") return `Layer ${r.horizon}`;
  if (["build","reuse","unavailable"].includes(r.clock)) return named(r.clock);
  return `${named(r.clock)} · ${r.horizon} call${r.horizon===1?"":"s"}`;
}
function sourceFile(v,r) {
  const filename = r.scope === "registered" ? (v.folder.startsWith("data/")?"decisions":"registered-decisions") :
    ({specialist:"specialist", conversion:"conversion", admin:"admin-pairs", pointwise:"comparisons"})[r.scope];
  return `${v.folder}/${filename}.csv`;
}
function explanation(r) {
  if (!eligible(r)) {
    if (r.reason==="terra different definition") return "Terra measures a different kind of area. Its result cannot be ranked with planar coverage.";
    if (r.reason==="cogzilla failed") return "The Landsat request exceeded Cogzilla’s block limit.";
    return escape(r.reason || "No comparable timing was recorded.");
  }
  if (internal(r)) return "Both methods use this Skarve build. SKV is already converted. This result is separate from results against other tools.";
  if (registered(r)) return r.target==="skarve" ?
    "Direct reopens the original TIFF, calculates the statistics and returns the table." :
    "SKV reads a previously converted raster and returns the table. The timing excludes conversion.";
  if (specialist(r)) return "Both tools start with zones, build their operators and return four tables. The last call includes cleanup.";
  if (r.scope==="conversion") return "The SKV time includes one median build fee plus a query. This reuses the query measurements from the first stage.";
  if (r.clock==="reuse") return "Both tools are ready. Each round measures the median of the three additional calls after the first.";
  if (r.clock==="increment") return `Time for the additional layer ${r.horizon} alone.`;
  if (r.clock==="build") return "Only the time to prepare the operator is charged.";
  if (r.panel==="bundle") return "All four sources are available from the beginning.";
  if (r.clock==="all-in") return "The time includes applicable upfront preparation costs.";
  if (r.panel==="fixed" || r.panel==="arrivals") return `Elapsed time through call ${r.horizon}, including the first setup.`;
  return "A separate timing from this test. See the study methods for included work.";
}
function locate(v,r,opts={}) {
  const group = internal(r) ? "internal" : !eligible(r) ? "excluded" :
    groupOf(r) || (paid(r) ? "paid" : later(r) ? "reuse" : "all");
  return route("results",{group,case:r.case,cpus:r.cpus,target:r.target,rival:r.rival,
    detail:r.id,...opts},v.id);
}
function rowHistory(r) {
  if (!r.formal) return "";
  const points = allStudies.map(v=>[v,v.formal.find(b=>matches(r,b))]).filter(([,b])=>b);
  return `<div class="historyLine"><strong>Same matchup</strong>${points.map(([v,b])=>
    link(`${hash(v.id)} ${tag(b)}`,locate(v,b),v.id===selected.id?"here":"")).join("")}</div>`;
}
function alternate(r) {
  // Only link two different clocks from the same experiment and method pair.
  const related = selected.rows.filter(b=>b.case===r.case && b.cpus===r.cpus && b.rival===r.rival &&
    b.target===r.target && b.run===r.run && b.id!==r.id && eligible(b));
  const other = related.find(b=>
    (paid(r) && registered(b)) || (registered(r) && paid(b)) ||
    (later(r) && specialist(b)) || (specialist(r) && later(b)));
  if (!other) return "";
  const label = paid(other) ? "With conversion" : registered(other) ? "Without conversion" :
    later(other) ? "Later calls only" : "Setup and four calls";
  return link(`${label} · ${verdicts[other.outcome]} ${icon("arrow")}`,locate(selected,other),"action alternative");
}
function priceNote(r) {
  const bill = selected.prices[r.id];
  if (!bill) return "";
  const sustained = bill.observed_sustained ?
    `From call ${bill.observed_sustained}, cumulative SKV time stayed ahead through call ${r.n}.` :
    `No sustained lead within ${r.n} calls.`;
  return `<p>Conversion ${ms(bill.target_preparation_ms,6)} + query ${ms(bill.query_ms,6)}.
    ${sustained}</p>`;
}
function details(r) {
  const name = db.labels[r.case] || workload(r.case);
  return `<div class="details">
    <div class="detailHeading"><h3>${escape(name)}</h3>${hash(selected.id)}</div>
    <p>${explanation(r)}</p>
    ${eligible(r)?`<div class="facts">
      <div><small>${named(r.target)}</small><b>${ms(r.target_ms,6)}</b></div>
      <div><small>${named(r.rival)}</small><b>${ms(r.rival_ms,6)}</b></div>
      <div><small>Paired ratio</small><b>${fixed(r.ratio,6)}×</b></div>
      <div><small>${r.formal?"Simultaneous":"Pointwise"} interval</small><b>${fixed(r.low,5)} – ${fixed(r.high,5)}</b></div>
      <div><small>Measured rounds</small><b>${r.n}${r.stage ? " · " + r.stage : ""}</b></div>
    </div>
    <p>${r.formal ? "The decision uses the full interval." :
      "This label uses the median alone. The pointwise interval gives a " +
        ({win:"faster",loss:"slower",equivalent:"near-parity",inconclusive:"statistically uncertain"})[r.pointwise_direction] +
        " result."} ${named(r.target)} was quicker in ${r.lower_time_pairs} of ${r.n} rounds.</p>`:""}
    ${priceNote(r)}${alternate(r)}${rowHistory(r)}
    <div class="refs">${source(sourceFile(selected,r),"Source CSV")} ${r.run?runLink(r.run):""}
      ${selected.folder.startsWith("data/")?source(selected.folder + "/cells.csv","Timing medians"):""}
      ${source(selected.methods,"Methods")}</div>
  </div>`;
}
function tableRow(r, expanded) {
  const description = `${workload(r.case)}, ${r.cpus} CPUs, ${named(r.target)} vs ${named(r.rival)}, ${clockName(r)}`;
  const panel = `${named(r.panel)}${r.scope==="admin"?" · Retest":""}${r.selection && r.selection!=="all"?" · "+r.selection:""}`;
  return `<tr class="dataRow${expanded?" expanded":""}" data-id="${r.id}">
      <th scope="row"><button class="openRow" aria-label="Details for ${escape(description)}" aria-expanded="${expanded}"
        aria-controls="detail-${r.id}">${icon(expanded?"down":"next",16)}<span>${workload(r.case)}<small>${panel}</small></span></button></th>
      <td class="cpu">${r.cpus}<span class="mobile"> CPU${r.cpus===1?"":"s"}</span></td>
      <td class="mode">${named(r.target)}<small>${clockName(r)}</small></td>
      <td class="rival"><span class="mobile">vs </span>${escape(named(r.rival)).replace(".",".<wbr>")}<small>${named(r.kind)}</small></td>
      <td class="time"><span class="mobile">Skarve </span>${fixed(r.target_ms,3)}<span class="mobile"> ms</span></td>
      <td class="time"><span class="mobile">Other </span>${fixed(r.rival_ms,3)}<span class="mobile"> ms</span></td>
      <td class="ratio">${r.ratio===null?"—":fixed(r.ratio,3)+"×"}</td>
      <td class="resultTag">${tag(r)}</td>
    </tr>
    <tr id="detail-${r.id}" class="rowDetails" ${expanded?"":"hidden"}><td colspan="8">${expanded?details(r):""}</td></tr>`;
}
function grid(rows,page,detail) {
  if (!rows.length) return `<div class="empty"><h2>${params.get("outcome")==="loss"?"No confirmed losses match these filters":"No matching comparisons"}</h2>
    <p>Try a different result, workload or opponent.</p><button class="btn" id="clear">Clear filters</button></div>`;
  const start = (page-1)*perPage;
  return `<table class="dataTable">
    <thead><tr><th>Workload</th><th>CPUs</th><th>Skarve mode</th><th>Opponent</th>
      <th class="num">Skarve ms</th><th class="num">Other ms</th><th class="num">Ratio</th><th>Result</th></tr></thead>
    <tbody>${rows.slice(start,start+perPage).map(r=>tableRow(r,r.id===detail)).join("")}</tbody></table>
    <div class="pager"><span>${fmt(start+1)}–${fmt(Math.min(start+perPage,rows.length))} of ${fmt(rows.length)}</span>
      <button class="btn" data-move="-1" ${page<=1?"disabled":""}>${icon("back")}Previous</button>
      <button class="btn" data-move="1" ${start+perPage>=rows.length?"disabled":""}>Next${icon("next")}</button>
    </div>`;
}

function downloadCSV(rows,fields,name) {
  const csvCell = value => {
    let text = String(value ?? "");
    if (typeof value === "string" && /^\s*[=+@-]/.test(value)) text = "'" + text;
    return '"' + text.replaceAll('"','""') + '"';
  };
  const lines = [fields.join(","),...rows.map(row=>fields.map(k=>csvCell(row[k])).join(","))];
  const url = URL.createObjectURL(new Blob([lines.join("\r\n") + "\r\n"], {type:"text/csv;charset=utf-8"}));
  const a = document.createElement("a");
  a.href = url;
  a.download = "skarve-" + name + ".csv";
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(()=>URL.revokeObjectURL(url),2000);
}
function exportRows(rows, group) {
  const fields = ["candidate","label",...db.categories,...db.measures,"loss_over_5","source",
    "query_ms","target_preparation_ms","model_first","observed_first","observed_sustained"];
  const output = rows.map(r=>({...r, ...selected.prices[r.id], candidate:selected.sha,
    label:verdicts[r.outcome], loss_over_5:eligible(r)?r.slower:null, source:sourceFile(selected,r)}));
  downloadCSV(output,fields,selected.id + "-" + group);
}
function matchingText(r) {
  return r.searchable ??= [r.case,workload(r.case),db.labels[r.case],r.target,named(r.target),r.rival,named(r.rival),
    r.panel,named(r.panel),r.scope,r.clock,clockName(r),r.kind,r.run].join(" ").toLowerCase();
}
function compareBy(key) {
  switch(key) {
    case "ratio":
    case "reverse":
      return (a,b) => a.ratio===null || b.ratio===null ? (b.ratio!==null)-(a.ratio!==null) :
        (a.ratio-b.ratio)*(key==="ratio" ? 1 : -1);
    case "case": return (a,b)=>workload(a.case).localeCompare(workload(b.case),"en");
    case "rival": return (a,b)=>named(a.rival).localeCompare(named(b.rival),"en");
    default: return (a,b)=>a.id-b.id;
  }
}
function setupResults() {
  let group, pool, rows, page = Math.max(1,parseInt(params.get("page"),10)||1);
  let detail = params.has("detail") ? Number(params.get("detail")) : -1;
  let active;
  function refreshFields(preset) {
    group=$("f-group").value;
    pool=selected.rows.filter(membership[group]);
    $("scope").textContent=filters[group][1];
    if (selected.folder.startsWith("data/") && ["external","all"].includes(group)) {
      $("scope").textContent=group==="external" ?
        "This study tested Direct and existing SKV. Four-call testing began later." :
        "All registered external and internal slots. See the report for the other experiments.";
    }
    const main=[], more=[];
    if (group==="signals") {
      const byKind=["external","internal","previous"].map(k=>[k,pool.filter(r=>r.kind===k).length])
        .filter(([,n])=>n).map(([k,n])=>fmt(n)+" vs "+({external:"other tools",internal:"other modes",previous:"earlier builds"})[k]);
      $("scope").textContent=byKind.join(", ")+(selected.folder.startsWith("data/") ?
        ". Includes uncertain outcomes with median slowdowns above 5%." :
        ". These timings overlap and can describe the same trial.");
    }
    for (const [k,[label,display]] of Object.entries(dimensions)) {
      const opts=sortedOptions(pool,k,display);
      // A filter can become empty when moving from an old loss to an undefeated build.
      // Keep that choice visible so the user sees zero matches instead of a different list.
      const requested=preset.get(k);
      if (requested && !opts.some(([v])=>String(v)===requested)) {
        const sample=allStudies.map(v=>v.rows.find(r=>String(r[k])===requested)).find(Boolean);
        if (sample) opts.push([sample[k], display(sample[k])+" (0)"]);
      }
      if (opts.length<2) continue;
      if (["target","rival"].includes(k)) {
        for (const [i,[key,text]] of opts.entries()) {
          if (opts.some(([v])=>v!==key && display(v)===text))
            opts[i][1]=text+(key==="skarve"?" · registered":" · other tests");
        }
      }
      const control = labelSelect(k,[["","Any"],...opts],label,preset.get(k));
      (["case","target","cpus","outcome","rival"].includes(k)?main:more).push(control);
    }
    const expanded=["kind","panel","clock","horizon","selection","scope"].some(k=>preset.get(k));
    $("options").innerHTML=`<div class="filterList">
      <label class="field search"><span>Search</span><span class="searchBox">${icon("search",16)}
        <input id="q" type="search" placeholder="Find a result" value="${escape(preset.get("q")||"")}" autocomplete="off"></span></label>
      ${main.join("")}</div>${more.length ? `<details class="advanced" ${expanded?"open":""}>
        <summary>${icon("sliders")}More filters ${icon("down",15)}</summary>
        <div class="filterList">${more.join("")}</div></details>` : ""}`;
    active = [...$("options").querySelectorAll("select")];
    $("q").addEventListener("input",apply);
    update();
  }
  function update() {
    const test=active.filter(s=>s.value);
    const q=$("q").value.trim().toLowerCase();
    const terms=q.split(/\s+/).filter(Boolean);
    rows=pool.filter(r=>test.every(s=>String(r[s.name])===s.value) &&
      (!q || terms.every(t=>matchingText(r).includes(t))));
    rows.sort(compareBy($("sort").value));
    const open=rows.findIndex(r=>r.id===detail);
    if (open>=0) page=Math.floor(open/perPage)+1;
    else detail=-1;
    page=Math.min(page,Math.max(1,Math.ceil(rows.length/perPage)));
    const copy={group};
    test.forEach(s=>{ copy[s.name]=s.value; });
    if (q) copy.q=$("q").value;
    if (page>1) copy.page=page;
    if (detail!==-1) copy.detail=detail;
    if ($("sort").value!=="study") copy.sort=$("sort").value;
    const url=route("results",copy);
    params=new URLSearchParams(url.split("?")[1]);
    if (location.hash!==url) history.replaceState(null,"",url);
    $("table").innerHTML=grid(rows,page,detail);
    $("export").disabled=!rows.length;
    const counts=new Map();
    for (const row of rows) counts.set(row.outcome,(counts.get(row.outcome)||0)+1);
    $("count").innerHTML=`<strong>${fmt(rows.length)} ${rows.length===1?"row":"rows"}</strong>
      ${Object.keys(verdicts).filter(k=>counts.has(k)).map(k=>
        `<span class="tag ${k}">${verdicts[k]} · ${fmt(counts.get(k))}</span>`).join("")}`;
    $("note").innerHTML=`<p>Open a row for exact times and evidence. A ratio above 1× favors Skarve.
      Times are medians in milliseconds. Each ratio comes from matched runs on one worker.</p>
      <p>Win and Loss require the full interval to clear the margin. Faster and Slower describe median gaps only.
      ${link("Counting rules" + icon("arrow"),route("checks",{section:"guide"}))}</p>`;
  }
  function apply() {
    page=1;
    detail=-1;
    update();
  }
  function reset() {
    page=1;
    detail=-1;
    $("sort").value="study";
    refreshFields(new URLSearchParams());
  }
  function scrollTable() {
    $("count").scrollIntoView({block:"start"});
  }
  $("reset").onclick=reset;
  $("sort").onchange=apply;
  $("f-group").onchange=reset;
  $("options").onchange=e=>{ if(e.target.matches("select")) apply(); };
  $("export").onclick=()=>exportRows(rows,group);
  $("table").onclick=e=>{
    if (e.target.closest("#clear")) {reset(); $("q").focus(); return;}
    const move=e.target.closest("[data-move]");
    if (move) {
      page+=Number(move.dataset.move);
      detail=-1;
      update();
      scrollTable();
      $("table").querySelector(".openRow")?.focus({preventScroll:true});
      return;
    }
    const tr=e.target.closest(".dataRow");
    if (!tr || window.getSelection()?.toString()) return;
    const id=Number(tr.dataset.id);
    detail=detail===id ? -1 : id;
    update();
    const button=$("table").querySelector(`[data-id="${id}"] button`);
    button.focus({preventScroll:true});
    const area=$("detail-"+id);
    if (detail>=0 && area.getBoundingClientRect().bottom>innerHeight)
      button.closest("tr").scrollIntoView({block:"start"});
  };
  refreshFields(params);
}
