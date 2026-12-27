"use strict";

// Prices enter as integer nanoseconds. Keep exact integer comparisons even
// when a large number of complete batches would exceed Number.MAX_SAFE_INTEGER.
function setupMixView({data,q,el,engineName,number,ms,mib,download,setLink,source,root,cleanCPU,series}) {
  const groups = data.mixes;
  if (!groups.length) return () => {};
  const file = q("mix-file"), run = q("mix-run"), cpu = q("mix-cpu");
  const fields = q("mix-inputs"), output = q("mix-summary"), rows = q("mix-rows");
  const table = q("mix-table"), prices = q("mix-prices"), gaps = q("mix-gaps");
  const exportButton = q("mix-export");
  const names = {three:"3 km circle", thirty:"30 km circle", retail:"256 stores", stores:"256 stores",
    drive:"12 road catchments", hex:"2,048 H3 cells"};
  const caseName = key => names[key.split("_").at(-1)] || data.short[key] || key;
  const display = ns => {
    const t = Number(ns)/1e6;
    if (t >= 3600000) return number(t/3600000)+" h";
    if (t >= 60000) return number(t/60000)+" min";
    return t >= 1000 ? number(t/1000)+" s" : ms(t);
  };
  let group, result;
  q("mix-tab").hidden = false;
  setLink(q("mix-formula"),root+"workload_mix.py");

  // For every rival, solve b + n q < b' + n q' for integer n >= 1.
  function windowFor(row, active) {
    if (active.length < 2) return null;
    let first = 1n, last = null;
    for (const other of active) {
      if (row === other) continue;
      const delta = row.build - other.build;
      const saving = other.queries - row.queries;
      if (saving > 0n && delta >= 0n) {
        const lower = delta / saving + 1n;
        if (lower > first) first = lower;
      } else if (saving < 0n && delta < 0n) {
        const upper = (-delta - 1n) / -saving;
        if (last == null || upper < last) last = upper;
      } else if (saving <= 0n && delta >= 0n) return null;
    }
    return last != null && last < first ? null : {first,last};
  }

  function range(w) {
    if (w == null) return "Never";
    const low = w.first.toLocaleString("en-US");
    if (w.last == null) return low+"+";
    return w.last === w.first ? low : low+"–"+w.last.toLocaleString("en-US");
  }

  function calculate(counts) {
    const active = [], excluded = [];
    for (const reader of group.readers) {
      const reasons = [];
      let queries = 0n;
      counts.forEach((v,i) => {
        if (!v) return;
        if (reader.query_ns[i] == null) reasons.push(caseName(group.cases[i])+" — "+reader.errors[i]);
        else queries += BigInt(v)*BigInt(reader.query_ns[i]);
      });
      if (reasons.length) {
        excluded.push({engine:reader.engine,reasons});
      } else {
        const build = BigInt(reader.build_ns);
        active.push({engine:reader.engine, build, queries, bytes:reader.bytes, total:build+queries});
      }
    }
    active.sort((a,b) => a.total < b.total ? -1 : a.total > b.total ? 1 : 0);
    for (const row of active) row.window = windowFor(row,active);
    const case_counts = Object.fromEntries(group.cases.map((k,i)=>[k,counts[i]]));
    const {series,cpus,raster} = group;
    result = [...active,...excluded].map(r=>({
      series,case_counts,cpus,raster,engine:r.engine,available:!r.reasons,reasons:r.reasons || [],
      bytes:r.bytes,build_ns:r.build,queries_ns:r.queries,total_ns:r.total,
      first_mix:r.window?.first,last_mix:r.window?.last
    }));
    return {active,excluded};
  }

  function draw(active) {
    const figure = el("figure",null,"cost-plot"), caption = el("figcaption","Estimated time");
    const legend = el("span",null,"price-key");
    legend.append(el("span","Build","charge"),el("span","Calls","use"));
    caption.append(legend);
    figure.append(caption);
    const selected = active.slice(0,5);
    // Keep an eligible alternative visible if many SKV profiles dominate.
    const add = row => { if (row && !selected.includes(row)) selected.push(row); };
    add(active.find(r=>!r.engine.startsWith("skarve")));
    add(active.find(r=>r.engine==="skarve"));
    add(active.find(r=>r.engine==="skarve-skv"));
    selected.sort((a,b)=>active.indexOf(a)-active.indexOf(b));
    const end = Number(selected.at(-1).total);
    for (const row of selected) {
      const line = el("div",null,"price-line"), strip = el("span",null,"price-bar");
      strip.setAttribute("aria-hidden","true");
      for (const [k,v] of [["charge",row.build],["use",row.queries]]) {
        const bar = el("i",null,k);
        bar.style.width = 100*Number(v)/end+"%";
        strip.append(bar);
      }
      line.append(el("span",engineName(row.engine)),strip,el("strong",display(row.total)));
      figure.append(line);
    }
    if (selected.length<active.length) {
      figure.append(el("p","Showing the five lowest totals, the lowest external option and both standard Skarve paths when available.","hint"));
    }
    prices.append(figure);
  }

  function update() {
    const inputs = [...fields.querySelectorAll("input")];
    const counts = inputs.map(f=>f.valueAsNumber);
    output.replaceChildren();
    prices.replaceChildren();
    table.replaceChildren();
    rows.hidden = gaps.hidden = exportButton.disabled = true;
    if (inputs.some(f=>!f.validity.valid || !Number.isSafeInteger(f.valueAsNumber))) {
      output.append(el("p","Enter a whole number from 0 to "+number(data.mix_limit)+" for each request."));
      return;
    }
    const calls = counts.reduce((x,y)=>x+y,0);
    if (!calls) {
      output.append(el("p","Add at least one call to see a cost estimate."));
      return;
    }
    const {active,excluded} = calculate(counts);
    if (excluded.length) {
      gaps.hidden = false;
      const list = q("mix-excluded");
      list.replaceChildren();
      for (const row of excluded) {
        const reasons = el("ul");
        for (const msg of row.reasons) reasons.append(el("li",msg));
        const item = el("li",engineName(row.engine));
        item.append(reasons);
        list.append(item);
      }
      q("mix-excluded-title").textContent=number(excluded.length)+" unavailable for this mix";
    }
    exportButton.disabled = false;
    if (!active.length) {
      output.append(el("p","No reader has comparable measurements for all selected calls."));
      return;
    }
    const best = active[0];
    const names = active.filter(r=>r.total===best.total).map(r=>engineName(r.engine));
    output.append(el("span","Lowest modeled total · "+number(calls)+(calls===1?" call":" calls"),"caption"),
      el("h3",names.join(", ")+" · "+display(best.total)));
    const build = best.build ? display(best.build)+" to prepare and "+display(best.queries)+" for calls" :
                  "No preparation charge";
    const switches = active.filter(r=>r.window && r.window.first > 1n)
      .sort((a,b)=>a.window.first < b.window.first ? -1 : 1);
    const hint = switches.length ? " At "+switches[0].window.first.toLocaleString("en-US")+
      " repetitions of this mix, "+engineName(switches[0].engine)+" becomes cheapest." : "";
    output.append(el("p",(names.length===1 ? build+"." : "These totals are equal at the recorded precision.")+hint));
    draw(active);
    rows.hidden = false;
    const tr = table.createTHead().insertRow();
    for (const h of ["Reader","Build","Calls","Total","Extra file","Cheapest at repeats"]) {
      const th = el("th",h);
      th.scope = "col";
      tr.append(th);
    }
    const body = table.createTBody();
    for (const r of active) {
      const tr = body.insertRow(), name = el("th",engineName(r.engine));
      name.scope = "row";
      tr.append(name);
      for (const value of [r.build ? display(r.build) : "None",display(r.queries),display(r.total),
                           r.bytes ? mib(r.bytes) : "None",active.length>1 ? range(r.window) : "—"]) {
        tr.append(el("td",value));
      }
    }
  }

  function choose(node, keys, label) {
    const previous = node.value;
    node.replaceChildren(...[...new Set(keys)].map(key=>new Option(label(key),String(key))));
    if ([...node.options].some(o=>o.value===previous)) node.value = previous;
    node.disabled = node.options.length===1;
  }
  function load() {
    const related = groups.filter(g=>g.raster===file.value);
    choose(run,related.map(g=>g.series),s=>{
      const a=series[s];
      return a.title+" · "+cleanCPU(a)+(a.location==="Local"?"":" · "+s.slice(-4));
    });
    const choices = related.filter(g=>g.series===run.value);
    choose(cpu,choices.map(g=>g.cpus).sort((a,b)=>b-a),n=>String(n));
    const old = group;
    group = choices.find(g=>String(g.cpus)===cpu.value);
    const host = series[group.series];
    setLink(q("mix-source"),source(host));
    q("mix-context").textContent = host.title+" · "+cleanCPU(host)+" · "+
      number(group.readers.length)+" configurations · warm file calls";
    if (!old || old.raster!==group.raster || old.cases.join()!==group.cases.join()) {
      const last = Object.fromEntries([...fields.querySelectorAll("input")].map(f=>[f.name,f.value]));
      fields.replaceChildren();
      for (const k of group.cases) {
        const row = el("label",caseName(k));
        const input = el("input");
        Object.assign(input,{type:"number",inputMode:"numeric",name:k,required:true,
          min:"0",step:"1",max:String(data.mix_limit),value:old?.raster===group.raster ? (last[k]??"1") : "1"});
        input.setAttribute("aria-describedby","mix-help");
        row.append(input);
        fields.append(row);
      }
    }
    update();
  }
  fields.addEventListener("input",update);
  for (const input of [cpu,run,file]) input.addEventListener("change",load);
  q("mix-reset").addEventListener("click",()=>{
    for (const input of fields.querySelectorAll("input")) input.value = 1;
    update();
  });
  exportButton.addEventListener("click",()=>download("mix",result));
  return () => {
    if (group) return;
    choose(file,groups.map(g=>g.raster),id=>data.datasets[id]);
    load();
  };
}
