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
      ${readerReview(v)}
      ${v.layout ? repeatSummary(v) : ""}
      ${v.review?.status==="open" ? `<p><strong>Why the hold?</strong> The numerical tests passed. In two Rust reducers,
        a pointer can advance too far after the final read. The tests cannot prove the extra space exists.
        ${external(root+"/pull/20#issuecomment-"+v.review.comment,"See the source review")}</p>` : ""}
      ${v.review?.status==="resolved" ? `<p><strong>Pointer repair verified.</strong> The byte and Float32 loops
        now calculate the next offset as an integer. A pointer is formed only to read a sample.
        An independent check covered ${fmt(v.review.spans)} last-row spans.
        ${source(folderFor(v)+"source_cursor.py","Check the six changes")}</p>` : ""}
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

// Keep earlier links for SKV and Direct. A fixed recipe is run on each build itself.
const comparisons=[
  ["rc-skv","SKV vs c49fa75"],["rc-direct","Direct vs c49fa75"],
  ["delta128","SKV vs Delta 128"],["delta256","SKV vs Delta 256"],
  ["band256","SKV vs Plain 256"],["auto","SKV vs explicit auto"]
];
function chartSample(ref,fresh) {
  if (ref==="rc-skv") return fresh?"fresh":"initial";
  return (ref==="rc-direct"?"direct":ref)+(fresh?"Fresh":"");
}
function releaseHistory() {
  const valid=(k,options)=>options.find(([id])=>id===params.get(k))?.[0] ?? options[0][0];
  const sample=params.get("sample");
  const ref=comparisons.find(([key])=>[chartSample(key,false),chartSample(key,true)].includes(sample))?.[0] || "rc-skv";
  const repeat=sample===chartSample(ref,true);
  const rasters=[["","All rasters"],...Object.entries(rasterNames)];
  const cores=[["","Both budgets"],["1","1 CPU"],["4","4 CPUs"]];
  return `${title("Release checks over time",
      `<button id="chartExport" class="btn primary">${icon("download")}Export CSV</button>`)}
    <div class="historySwitch">${link("Compare external matchups"+icon("arrow"),route("evolution",{mode:"registered"}))}</div>
    <div class="panel spot" id="releaseHistory">
      <h2 id="historyTitle"></h2>
      <p>Left of zero is faster. A dot marks the median change in query time.
        Red means the whole interval lies beyond +5%. Select a build for details.</p>
      <div class="layoutFilters chartFilters">
        ${labelSelect("reference",comparisons,"Comparison",ref)}
        ${labelSelect("sample",[["initial","First pass"],["fresh","Main repeats"]],"Study",repeat?"fresh":"initial")}
        ${labelSelect("raster",rasters,"Workload",valid("raster",rasters))}
        ${labelSelect("cores",cores,"Budget",valid("cores",cores))}
      </div>
      <div id="chartBody" aria-live="polite"></div>
      <div class="refs">${link("Inspect the three-worker checks"+icon("arrow"),
         route("results",{view:"stores"},latest))}</div>
    </div>`;
}
function paintHistory() {
  const val=k=>$("f-"+k).value;
  const ref=val("reference"), raster=val("raster"), cores=val("cores");
  const fresh=val("sample")==="fresh", sample=chartSample(ref,fresh);
  const fixedRecipe=!ref.startsWith("rc-");
  const versions=[db.previous,db.subset,db.retest,db.release];
  const matches=r=>r.reference===ref && (!cores || +cores===r.cpus) && (!raster || raster===r.case);
  const value=r=>({
    mid:fresh?r.repeat:r.change_pct,
    lo:100*(1/(fresh?r.repeat_high:r.upper)-1),
    hi:100*(1/(fresh?r.repeat_low:r.lower)-1),
    result:fresh?r.repeat_result:r.result
  });
  const measured=r=>!fresh || r.repeat!=null;
  const group=r=>versions.map(v=>v.layout.find(k=>matches(k) && k.case===r.case && k.cpus===r.cpus && k.shape===r.shape));
  const rows=db.release.layout.filter(matches).sort((a,b)=>a.case.localeCompare(b.case) || a.cpus-b.cpus)
    .map(group).filter(series=>series.some(measured));
  const ends=rows.flat().filter(measured).flatMap(t=>[value(t).lo,value(t).hi]);
  const limit=Math.max(10,Math.ceil(Math.max(0,...ends.map(Math.abs))/5)*5);
  const position=n=>50+50*n/limit;
  const recipeName=k=>k==="band256"?"Plain 256":layoutChoices[k];
  const benchmark=fixedRecipe?recipeName(ref):"c49fa75";
  const method=ref==="rc-direct"?"Direct":"Default SKV";
  $("historyTitle").textContent=method+" vs "+benchmark+(fixedRecipe?" on each build":"");
  function plot(r,i) {
    const id=short(versions[i].sha);
    if (!measured(r)) return `<div class="timeMark missing">${hash(id)}<span>No main repeat</span></div>`;
    const v=value(r);
    const interval=signedPct(v.lo)+" to "+signedPct(v.hi);
    const href=route("results",{view:"layout",raster:r.case,bands:r.shape,cores:r.cpus,ref},id);
    const recipe=fixedRecipe ? recipeName(r.target) : "";
    const label=`${rasterNames[r.case]} · ${r.shape} · ${r.cpus} CPU · ${id} · ${recipe || method} vs ${benchmark} · ${signedPct(v.mid)} · ${interval} · ${verdicts[v.result]}`;
    return `<a class="timeMark result-${v.result}" href="${escape(href)}" title="${label}" aria-label="${label}">
      ${hash(id)}<span class="timeRail" aria-hidden="true">
        <i class="timeLimit" style="left:${position(5)}%"></i>
        <i class="timeRange" style="left:${position(v.lo)}%;width:${position(v.hi)-position(v.lo)}%"></i>
        <i class="timePoint" style="left:${position(v.mid)}%"></i>
      </span>
      <strong>${signedPct(v.mid)}</strong><small>${verdicts[v.result]}${recipe?`<span>${recipe}</span>`:""}</small>
    </a>`;
  }
  $("chartBody").innerHTML=`<p><strong>${rows.length} ${rows.length===1?"setting":"settings"}</strong> · ${fresh?
    "21 fresh pairs per repeat. Settings with no repeats are hidden.":
    "61 pairs per estimate."} Each build ran on a separate worker.</p>
    ${fixedRecipe?`<p>Each row names the default layout. The opponent is a setting on the same build. ${ref==="band256"||rows.some(series=>series.some(r=>r.target==="band256"))?"Plain 256 uses no predictor. ": ""}${ref==="auto"?
      "Explicit auto uses the same layout as the default.":"When both layouts match, the comparison measures repeatability."}</p>`:""}
    ${rows.length?`<div class="chartLegend"><span>−${limit}%</span><span>0%</span><span>+${limit}%</span></div>
      <div class="chartRows">${rows.map(series=>{
        const a=series[0];
        return `<div class="chartRow">
        <strong>${rasterNames[a.case]}<small>${a.shape} · ${a.cpus} CPU${a.cpus===1?"":"s"}</small></strong>
        <div>${series.map(plot).join("")}</div></div>`;
      }).join("")}</div>`:
      `<p>${fresh?"No main repeats match these settings. Choose First pass to see the original measurements.":"No settings match this filter."}</p>`}`;
  $("chartExport").disabled=!rows.length;
  $("chartExport").onclick=()=>downloadCSV(rows.flatMap(series=>series.map((r,i)=>{
    const build=versions[i];
    const v=measured(r)? value(r) : null;
    return {candidate:build.sha,reference_sha:fixedRecipe?build.sha:build.parent,
      case:r.case,shape:r.shape,bands:r.bands,cpus:r.cpus,target:r.target,reference:ref,
      study:val("sample"),change_pct:v?.mid,lower_pct:v?.lo,upper_pct:v?.hi,result:v?.result ?? "not measured",
      candidate_ms:fresh?r.repeat_ms:r.default_ms,reference_ms:fresh?r.repeat_reference_ms:r.reference_ms,
      run:fresh?r.repeat_run:r.run};
  })),["candidate","reference_sha","case","shape","bands","cpus","target","reference","study",
    "change_pct","lower_pct","upper_pct","result","candidate_ms","reference_ms","run"],"history-"+sample);
  const url=route("evolution",{mode:"release",sample,raster,cores});
  rememberFilters(url);
}

// A long-lived reader pair and independent launches answer different questions.
const readerNames={first:"First pass",a:"Repeat A",b:"Repeat B",fresh:"Fresh starts"};
function readerReview(v) {
  const tests=v.layout?.filter(r=>r.readers);
  if (!tests?.length) return "";
  function checkRow(r,worker) {
    const points=r.readers[worker];
    const prefix={first:"",a:"control_a_",b:"control_b_",fresh:"repeat_"}[worker];
    const result=r[prefix+"result"];
    const change=worker==="fresh"?r.repeat:r[prefix+"change_pct"];
    const count=points.filter(t=>t.change_pct>5).length;
    const series=points.map(t=>{
      const label=`${readerNames[worker]} · ${t.pairs>1?"Start":"Round"} ${t.sample} · ${signedPct(t.change_pct)}`;
      return `<button title="${label}" aria-label="${label}" class="${t.change_pct>5?"over":""}"
        tabindex="${t.sample===1?"0":"-1"}"></button>`;
    });
    return `<div class="readerSeries" data-worker="${worker}">
      <strong>${readerNames[worker]}</strong>
      <div class="readerSamples" role="group" aria-label="${readerNames[worker]}">${series.join("")}</div>
      <span>${count} / ${points.length} &gt;5%</span>
      <span class="readerOutcome ${result==="loss"?"downside":""}"><strong>${signedPct(change)}</strong> ${verdicts[result]}</span>
    </div>`;
  }
  return `<div id="readers" tabindex="-1">
    <h3>Did the first-pass loss repeat?</h3>
    <p>Each of the first three workers used one pair of readers for 61 rounds.
      The last worker started 21 pairs of processes, with nine rounds each.
      Each fresh start shows the median of nine paired ratios. Dividing the two time medians can give a different percentage.
      Amber marks a slowdown over 5%. Select a mark or use the arrow keys to inspect it.</p>
    ${tests.map((r,i)=>{
      const again=[r.control_a_result,r.control_b_result,r.repeat_result].filter(d=>d==="loss").length;
      const other=r.reference==="rc-skv"?"c49fa75":layoutChoices[r.reference]+" on the same build";
      const low=signedPct(100*(1/r.repeat_high-1)), high=signedPct(100*(1/r.repeat_low-1));
      const margin=r.repeat_result==="loss"?"The full interval is beyond the 5% margin.":
        r.repeat_low>20/21?"That rules out a 5% slowdown on this worker.":"A slowdown over 5% remains possible.";
      return `<section class="readerCheck">
        <h3>${rasterNames[r.case]} · ${r.shape} · ${r.cpus} CPU${r.cpus===1?"":"s"}</h3>
        <p>Default SKV vs ${other}. ${again?`${again} of the three repeats also showed a loss.`:
          "None of the three repeats confirmed the loss."} The original result still counts under the release rule.</p>
        ${Object.keys(readerNames).map(k=>checkRow(r,k)).join("")}
        <div class="readerDetail" aria-live="polite"></div>
        <p>Fresh starts gave ${signedPct(r.repeat)} with a simultaneous interval from ${low} to ${high}. ${margin}</p>
        ${v.stability.cli_mismatches?`<p>The timed libraries matched across workers. The separate CLI checksum differed on both extra workers.
          ${source(folderFor(v)+"BINARIES.md","Binary checks")}</p>`:""}
        <div class="refs"><button class="btn readerExport">${icon("download")}Export 204 observations</button>
          ${link("Compare layouts"+icon("arrow"),route("results",{view:"layout",raster:r.case,bands:r.shape,
            cores:r.cpus,ref:r.reference}))}
          ${source(folderFor(v)+"STABILITY_RESULTS.md","All intervals")}</div>
      </section>`;
    }).join("")}
  </div>`;
}
function setupReaders() {
  const tests=selected.layout.filter(r=>r.readers);
  document.querySelectorAll(".readerCheck").forEach((el,i)=>{
    const test=tests[i];
    const detail=el.querySelector(".readerDetail");
    function inspect(button,t,kind) {
      el.querySelector(".readerSamples .current")?.classList.remove("current");
      button.classList.add("current");
      detail.innerHTML=`<strong>${readerNames[kind]} · ${kind==="fresh"?"Start":"Round"} ${t.sample} · ${signedPct(t.change_pct)}</strong>
        <span>Default ${ms(t.current_ms,4)} vs ${ms(t.reference_ms,4)}</span>
        <span>CPU ${ms(t.current_cpu_ms,4)} vs ${ms(t.reference_cpu_ms,4)}</span>
        <span>Logical reads ${fmt(t.current_logical_read)} vs ${fmt(t.reference_logical_read)} bytes</span>
        ${runLink(t.run)}`;
    }
    for (const row of el.querySelectorAll(".readerSeries")) {
      const kind=row.dataset.worker;
      const buttons=[...row.querySelectorAll("button")];
      function go(index) {
        const button=buttons[index];
        row.querySelector('button[tabindex="0"]').tabIndex=-1;
        button.tabIndex=0;
        inspect(button,test.readers[kind][index],kind);
      }
      buttons.forEach((button,j)=>{
        button.onclick=button.onfocus=()=>go(j);
        button.onkeydown=e=>{
          const keys={ArrowLeft:j-1,ArrowRight:j+1,Home:0,End:buttons.length-1};
          if(!Object.hasOwn(keys,e.key)) return;
          e.preventDefault();
          buttons[Math.max(0,Math.min(buttons.length-1,keys[e.key]))].focus();
        };
      });
      if(kind==="first") go(0);
    }
    el.querySelector(".readerExport").onclick=()=>{
      const rows=Object.entries(test.readers).flatMap(([worker,points])=>points.map(t=>({
        candidate:selected.sha,case:test.case,shape:test.shape,cpus:test.cpus,reference:test.reference,worker,...t
      })));
      downloadCSV(rows,Object.keys(rows[0]),selected.id+"-first-pass-"+(i+1));
    };
  });
}
