const methods = {direct:"Direct TIFF",auto:"Existing SKV",plan:"ZonalPlan · setup + 4 calls"};

function spotCheck() {
  const last=selected, current=last.id, previous=short(last.parent);
  const passed=Object.values(last.admin).every(r=>r.excludes_over_5);
  return `${title(`Speed check ${hash(current)}`,
    `<button class="btn primary" id="spotExport">${icon("download")}Export CSV</button>`)}
    <div class="resultIntro">Rwanda admin · 416 areas · 1 CPU · ${last.pairs} measured pairs per method</div>
    <div class="panel spot">
      <div class="panelTitle"><h2>${passed?"All three paths cleared the 5% slowdown check":"The 5% slowdown check remains open"}</h2><span class="badge ${passed?"go":"hold"}">${passed?"PASS":"CHECK"}</span></div>
      <p>${hash(current)} ran against ${hash(previous)} on the same worker.
        All ${fmt(last.fields)} values matched. No other tools ran in this check.</p>
      <div class="timings">
        <div class="timing head"><span>Method</span><span>${previous}</span><span>${current}</span>
          <span>Paired change</span><span>Interval</span></div>
        ${Object.entries(methods).map(([k,label])=>{
          const r=last.admin[k];
          return `<div class="timing"><strong>${label}</strong>
            <span><small>${previous}</small>${ms(r.previous_ms,6)}</span>
            <span><small>${current}</small>${ms(r.candidate_ms,6)}</span>
            <span><small>Paired change</small>${signedPct(r.change_percent)}</span>
            <span><small>Interval</small>${signedPct(r.change_lower)} to ${signedPct(r.change_upper)}</span></div>`;
        }).join("")}
      </div>
      <p>Positive means slower. Percentages use matched runs on the same worker. The two time columns show separate medians.</p>
      <div class="refs">${runLink(last.run)} ${source(folderFor(selected)+"pairs.csv","All timing pairs")}
        ${link("Correctness checks" + icon("arrow"),route("checks"))}</div>
    </div>
    <div class="switchStudy">
      <h2>Looking for the 302 wins?</h2>
      <p>${hash(parentId)} was the last version tested against other tools. The checks on this build compare Skarve versions.</p>
      ${see(builds.get(parentId),{},"See all 302 matchups" + icon("arrow"),"btn primary")}
    </div>`;
}
function exportSpot() {
  const last=selected;
  const rows=Object.entries(methods).map(([k,method])=>({candidate:last.sha,previous:last.parent,
    method,case:"admin",cpus:1,n:last.pairs,run:last.run,...last.admin[k]}));
  downloadCSV(rows,["candidate","previous","method","case","cpus","n","run","previous_ms",
    "candidate_ms","ratio","lower","upper","change_percent","change_lower","change_upper","verdict"],
    last.id+"-admin");
}

const modes={registered:"Direct + SKV",direct:"Direct",skv:"Existing SKV",specialist:"Four calls"};
function evolution() {
  if (params.get("mode")==="release") return releaseHistory();
  const mode=Object.hasOwn(modes,params.get("mode")) ? params.get("mode") : "registered";
  const onlyLosses=params.get("losses")==="yes";
  const timeline=allStudies.filter(v=>v.rows.some(membership[mode]))
    .map(v=>({v,rows:v.formal.filter(membership[mode])}));
  const tasks=[...new Set(timeline[0].rows.map(r=>r.case))];
  const budgets=[1,4];
  const scopes=Object.entries(modes).map(([k,name])=>
    link(name,route("evolution",{mode:k,losses:onlyLosses?"yes":""}),k===mode?"active":"")).join("");
  const names=timeline.map(({v})=>`<th scope="col" class="${v.id===selected.id?"picked":""}">${link(`${hash(v.id)}<small>${v.name}</small>`,route("overview",{},v.id),"")}</th>`).join("");
  const body=[];
  for (const task of tasks) for (const cpus of budgets) {
    const slices=timeline.map(({v,rows})=>({v,rows:rows.filter(r=>r.case===task && r.cpus===cpus)}));
    if (onlyLosses && !slices.some(({rows})=>lossCount(rows))) continue;
    const cells=slices.map(({v,rows})=>{
      const n=wins(rows), lost=lossCount(rows), other=rows.length-n-lost;
      const cls=lost?"hasLoss":other?"hasOther":"hasWins";
      const tooltip=`${v.id} · ${workload(task)} · ${cpus} CPUs · ${n} won, ${lost} lost, ${other} uncertain`;
      const result=`<strong>${n}/${rows.length}</strong><span>${lost?lost+" lost":other?other+" ?":"All won"}</span>`;
      return `<td><a class="heat ${cls}" aria-label="${tooltip}" title="${tooltip}"
        href="${escape(route("results",{group:mode,case:task,cpus},v.id))}">${result}</a></td>`;
    }).join("");
    body.push(`<tr><th scope="row">${workload(task)}<small>${cpus} CPU${cpus===1?"":"s"}</small></th>${cells}</tr>`);
  }
  return `${title("How Skarve evolved")}
    <p>Follow the same matchups across builds. Each column uses that build’s own paired results.</p>
    <p class="historyScope">${!selected.rows ?
      `${hash(selected.id)} was tested against an earlier Skarve build. ${link("View timings"+icon("arrow"),route("results"))}` :
      timeline.some(({v})=>v===selected) ?
        `Selected build ${hash(selected.id)} · ${link("Open overview" + icon("arrow"),route("overview"))}` :
        `${hash(selected.id)} predates four-call tests.`}</p>
    <div class="modeBar">${scopes}</div>
    <p class="historySwitch">${link("Compare release checks against c49fa75"+icon("arrow"),
         route("evolution",{mode:"release",raster:"brussels_20_stores"},latest))}</p>
    <div class="panel matrix">
      <div class="panelTitle">
        <h2>Wins out of ${timeline[0].rows.length} matchups</h2>
        <label class="tick"><input type="checkbox" id="onlyLosses" ${onlyLosses?"checked":""}>Only rows with a loss</label>
      </div>
      <p>${mode==="specialist"?"Four-call testing began with d4207ab. ":""}Select a cell to inspect the rivals. Red means at least one confirmed loss. Gray means some results were uncertain and none were losses.</p>
      <div class="matrixScroll" role="region" aria-label="Wins by workload and build" tabindex="0">
        <table class="heatTable">
          <thead><tr><th scope="col">Workload</th>${names}</tr>
            <tr class="totals"><th scope="row">All workloads</th>${timeline.map(({v,rows})=>
              `<td>${see(v,{group:mode},`<b>${wins(rows)} wins</b><small>${lossCount(rows)} lost · ${rows.length-wins(rows)-lossCount(rows)} uncertain</small>`,"")}</td>`
            ).join("")}</tr></thead>
          <tbody>${body.join("")}</tbody>
        </table>
      </div>
      <p class="matrixNote">Counts include eligible opponents only. ${link("How to read results" + icon("arrow"),route("checks",{section:"guide"}))}</p>
    </div>`;
}
function setupHistory() {
  if ($("releaseHistory")) {
    for (const select of document.querySelectorAll(".chartFilters select")) select.onchange=paintHistory;
    paintHistory();
    return;
  }
  $("onlyLosses").onchange=e=>{
    location.hash=route("evolution",{mode:params.get("mode"),losses:e.target.checked?"yes":""});
  };
}
function guide() {
  return `<section class="guide" id="guide" tabindex="-1">
    <h2>How to read the dashboard</h2>
    <dl>
      <dt>Why are there red results next to 302 wins?</dt>
      <dd>${hash(parentId)} won all 248 eligible Direct and existing SKV matchups and all 54 four-call matchups.
        Older builds lost some of those races. Charging for conversion, timing only later calls or comparing Skarve with itself can change the winner.
        Later release checks compare Skarve with an earlier Skarve build. They do not repeat the 302 races.</dd>
      <dt>What does a matchup count?</dt>
      <dd>One Skarve method against one rival setting, on one workload with one CPU budget.
        For Direct and SKV, nine workloads × two budgets × two methods × eight settings give 288 slots.
        We exclude 36 Terra slots with a different area rule and four Cogzilla slots that exceeded a reader limit.
        This leaves 248. Four-call tests add 42 fixed-zone and 12 new-layer matchups.</dd>
      <dt>What is a win or loss?</dt>
      <dd>Compare the opponent’s time to Skarve’s time within each round. Above 1× favors Skarve.
        We call a win when the entire simultaneous interval is above 1.05× and a loss when it is below 20/21×.
        An interval fully within those margins means equivalent. The rest are uncertain. Registered and four-call tests use separate uncertainty calculations.</dd>
      <dt>What does “slower &gt;5%” mean?</dt>
      <dd>The middle paired ratio fell below 20/21. These extra measurements can be useful even when there is too much uncertainty to call a formal loss.
        Multiple timings can come from the same run. Adding them up would count the same work more than once.</dd>
      <dt>Why can the reported ratio differ from the times?</dt>
      <dd>The two times are separate medians. The ratio is the median of matched ratios.
        Runners differ, so use the paired result inside each comparison. Avoid dividing times from different builds or machines.</dd>
    </dl>
    <div class="refs">${source("round2/METHODS.md","Full study methods")} ${source("round2/LOSSES.md","Other timings")}
      ${link("Latest overview" + icon("arrow"),route("overview",{},latest))}</div>
  </section>`;
}
function checks() {
  const v=selected;
  const last=v.rows ? db.final : v;
  const controls=last.controls;
  const checks=[
    ["Stepped polygons",`${fmt(last.steps)} passed, including ${fmt(last.fixed)} corrected results`],
    ["Additional shapes",`${fmt(last.extra)} geometry checks passed`],
    ["Large integer IDs",`${last.ids} distinct IDs survived Python to Node transfer`],
    ["Memory limits",`${last.budgets} budget checks passed`],
    ["Multiple raster blocks",`${fmt(last.blocks)} matching rows`],
    ["Rank and class ties",`${fmt(controls.ties)} checked`],
    ["SKV stacks",`${fmt(controls.stacks)} query rows checked`],
    ["Platform and distribution",`All ${last.jobs} required jobs passed`]
  ];
  if (v.layout) checks.push(...releaseChecks(v));
  return `${title(`Release verification ${hash(v.id)}`)}
    <div class="panel verify">
      <div class="decision">${badge(v)} <h2>${v.status==="GO"?"Release checks passed":"Release on hold"}</h2></div>
      <p>${v.layout ? releaseNote(v) : v.note} ${v.rows?"Winning speed tests cannot override a wrong answer.":""}</p>
      ${v.layout ? repeatSummary(v) : ""}
      ${v.review?.status==="open" ? `<p><strong>Why the hold?</strong> The numerical tests passed. In two Rust reducers,
        a pointer can advance too far after the final read. The tests cannot prove the extra space exists.
        ${external(root+"/pull/20#issuecomment-"+v.review.comment,"See the source review")}</p>` : ""}
      ${v.local ? `<p>${v.local.current.late_cache ?
        "On a cache hit a Rust callback can finish before a late write is detected." :
        "All eight writes during Rust callbacks were detected before the call returned, including cache hits."}
        Always verify the source after the scan. The tested Python and Node calls blocked every changed result.
        ${source(folderFor(v)+"CHECKS.md","Read the mutation checks")}</p>` : ""}
      ${!v.rows ? `<dl>${checks.map(([name,result])=>`<div><dt>${name}</dt><dd>${result}</dd></div>`).join("")}</dl>
        <p>Checks also covered affine grids, partitions, codecs and remote reads. ${v.overlap ?? 9} HTTP profiles still read overlapping payloads.</p>` :
        `<p>${link("See the latest verification" + icon("arrow"),route("checks",{},latest))}</p>`}
      <div class="refs">${source(v.report,"Full verdict")} ${source(v.methods,"Protocol")}
        ${!v.rows ? source(folderFor(v)+"RUNS.md","Public jobs") : source(v.losses,"Recorded losses")}
        ${link((!v.rows?"Speed check":"Benchmark results")+icon("arrow"),route("results"))}
      </div>
    </div>${guide()}`;
}

// All release studies use c49fa75. Show within-worker changes and their intervals only.
function releaseHistory() {
  const field=(k,options,label)=>labelSelect(k,options,label,
    options.some(([id])=>id===params.get(k)) ? params.get(k) : options[0][0]);
  return `${title("Release checks over time")}
    <p>${link("Compare external matchups"+icon("arrow"),route("evolution",{mode:"registered"}))}</p>
    <div class="panel spot" id="releaseHistory">
      <h2>How did each build perform against ${hash("c49fa75")}?</h2>
      <p>Each point shows the change in query time on one worker. The line shows the simultaneous interval.
        Left of zero is faster. A confirmed loss lies entirely past the +5% mark.
        Select a build to open its measurements.</p>
      <div class="layoutFilters chartFilters">
        ${field("sample",[["initial","SKV · first pass"],["fresh","SKV · main repeats"],["direct","Direct · first pass"],["directFresh","Direct · main repeats"]],"Study")}
        ${field("raster",[["","All rasters"],...Object.entries(rasterNames)],"Workload")}
        ${field("cores",[["","Both budgets"],["1","1 CPU"],["4","4 CPUs"]],"Budget")}
      </div>
      <div id="chartBody" aria-live="polite"></div>
      <div class="refs">${link("Inspect the three-worker checks"+icon("arrow"),
         route("results",{view:"stores"},latest))}</div>
    </div>`;
}
function paintHistory() {
  const val=k=>$("f-"+k).value;
  const sample=val("sample"), raster=val("raster"), cores=val("cores");
  const fresh=sample==="fresh" || sample==="directFresh";
  const ref=sample.startsWith("direct")?"rc-direct":"rc-skv";
  const versions=[db.previous,db.subset,db.release];
  const matches=r=>r.reference===ref && (!cores || +cores===r.cpus) && (!raster || raster===r.case);
  const rows=db.release.layout.filter(matches).sort((a,b)=>a.case.localeCompare(b.case) || a.cpus-b.cpus);
  const value=r=>({
    mid:fresh?r.repeat:r.change_pct,
    lo:100*(1/(fresh?r.repeat_high:r.upper)-1),
    hi:100*(1/(fresh?r.repeat_low:r.lower)-1),
    result:fresh?r.repeat_result:r.result
  });
  const group=r=>versions.map(v=>v.layout.find(k=>matches(k) && k.case===r.case && k.cpus===r.cpus && k.shape===r.shape));
  const measured=r=>!fresh || r.repeat!=null;
  const ends=rows.flatMap(r=>group(r).filter(measured).flatMap(t=>[value(t).lo,value(t).hi]));
  const limit=Math.max(10,Math.ceil(Math.max(0,...ends.map(Math.abs))/5)*5);
  const position=n=>50+50*n/limit;
  function plot(r,i) {
    const id=short(versions[i].sha);
    if (!measured(r)) return `<div class="timeMark missing">${hash(id)}<span>No main repeat</span></div>`;
    const v=value(r);
    const interval=signedPct(v.lo)+" to "+signedPct(v.hi);
    const href=route("results",{view:"layout",raster:r.case,bands:r.shape,cores:r.cpus,ref},id);
    const label=`${rasterNames[r.case]} · ${r.shape} · ${r.cpus} CPU · ${id} · ${signedPct(v.mid)} · ${interval} · ${verdicts[v.result]}`;
    return `<a class="timeMark result-${v.result}" href="${escape(href)}" title="${label}" aria-label="${label}">
      ${hash(id)}<span class="timeRail" aria-hidden="true">
        <i class="timeLimit" style="left:${position(5)}%"></i>
        <i class="timeRange" style="left:${position(v.lo)}%;width:${position(v.hi)-position(v.lo)}%"></i>
        <i class="timePoint" style="left:${position(v.mid)}%"></i>
      </span>
      <strong>${signedPct(v.mid)}</strong><small>${verdicts[v.result]}</small>
    </a>`;
  }
  $("chartBody").innerHTML=`<p><strong>${rows.length} shared settings</strong> · ${fresh?
    "Each repeat uses 21 process pairs. Extra workers appear in the detailed results.":
    "Each estimate uses 61 paired rounds."} The builds ran on different workers.</p>
    ${rows.length?`<div class="chartLegend"><span>−${limit}%</span><span>0%</span><span>+${limit}%</span></div>
      <div class="chartRows">${rows.map(a=>`<div class="chartRow">
        <strong>${rasterNames[a.case]}<small>${a.shape} · ${a.cpus} CPU${a.cpus===1?"":"s"}</small></strong>
        <div>${group(a).map(plot).join("")}</div></div>`).join("")}</div>`:
      "<p>No settings match this filter.</p>"}`;
  const url=route("evolution",{mode:"release",sample,raster,cores});
  if(location.hash!==url) history.replaceState(null,"",url);
}
