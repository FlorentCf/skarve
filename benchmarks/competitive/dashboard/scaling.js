"use strict";

function setupScalingView({rows,cells,q,el,shape,engineName,number,ms,bounds,download,
                           setLink,source,root,series}) {
  if (!rows.length) return () => {};
  const run = series[rows[0].series];
  const sample = cells.filter(c=>c.series===rows[0].series);
  const sizes = [...new Set(sample.map(c=>c.zones))].sort((a,b)=>a-b);
  const budgets = [1,2,4], pairs=[[1,2],[1,4],[2,4]];
  const reader=q("scale-reader"), slider=q("scale-size"), chart=q("scale-chart");
  const stores = n => n+" store"+(n===1?"":"s");
  const name = key => key==="skarve-skv" ? engineName(key) :
    key.endsWith("-cog") ? engineName(key.slice(0,-4))+" · COG" : engineName(key)+" · original";
  const cpus = n => n+" CPU"+(n===1?"":"s");
  // Use the same precision as bounds() to avoid rounding an estimate outside its interval.
  const ratio = v => v==null ? "—" : String(Number(v.toPrecision(4)))+"×";
  const interval = row => row?.eligible ? ratio(row.throughput_ratio)+" ("+bounds(row.pointwise)+")" : "—";
  q("scale-tab").hidden=false;
  setLink(q("scale-method"),root+"REPRODUCE.md#vary-cpu-budget-and-batch-size-together");
  setLink(q("scale-source"),source(run));
  for (const k of new Set(rows.map(r=>r.engine))) reader.add(new Option(name(k),k));
  slider.max=slider.value=String(sizes.length-1);
  let speed=true, measures, contrasts;
  const cell = (n,b) => measures.find(c=>c.zones===n && c.cpus===b);
  const compare = (n,a,b) => contrasts.find(r=>r.comparison==="cpus" && r.zones_from===n &&
    r.cpus_from===a && r.cpus_to===b);
  const value = c => c?.eligible ? speed ? c.zones*1000/c.ms : c.ms : null;
  const display = c => c?.eligible ? speed ? number(value(c))+" / s" : ms(c.ms) : c?.status || "—";

  function table() {
    const head=el("thead"), row=el("tr"), body=el("tbody");
    for (const title of ["Stores",...budgets.map(cpus),...pairs.map(([a,b])=>a+" → "+b+" CPUs (95% interval)")]) {
      const col=el("th",title);
      col.scope="col"; row.append(col);
    }
    head.append(row);
    for(const n of sizes) {
      const tr=el("tr"), key=el("th",n);
      key.scope="row"; tr.append(key);
      for(const b of budgets) tr.append(el("td",display(cell(n,b))));
      for(const [a,b] of pairs) tr.append(el("td",interval(compare(n,a,b))));
      body.append(tr);
    }
    q("scale-table").replaceChildren(head,body);
  }

  function plot() {
    const width=chart.clientWidth, height=width<420?242:278;
    if (!width || !measures) return;
    const values=measures.map(value).filter(v=>v!=null);
    if (!values.length) {
      chart.replaceChildren(el("p","No eligible timings for this reader."));
      return;
    }
    const step0=Math.max(...values)/4, unit=10**Math.floor(Math.log10(step0));
    const step=[1,2,2.5,5,10].find(v=>v*unit>=step0)*unit;
    const ticks=Math.ceil(Math.max(...values)/step);
    const tickText=v=>v>=1000?number(v/1000)+"k":number(v);
    const left=12+8*Math.max(...Array.from({length:ticks+1},(_,i)=>tickText(i*step).length));
    const right=width-17, bottom=height-29, top=14;
    const x=i=>left+i*(right-left)/(sizes.length-1);
    const y=v=>bottom-v*(bottom-top)/(step*ticks);
    const svg=shape("svg",{width,height,viewBox:"0 0 "+width+" "+height,role:"img",
      "aria-label":name(reader.value)+". "+q("scale-heading").textContent+
        " at 1, 2 and 4 CPUs, for batches of 1 to 256 stores. Values are in the table."});
    function text(x,y,label,anchor) {
      const node=shape("text",{x,y,"text-anchor":anchor});
      node.textContent=label; svg.append(node);
    }
    for (let i=0;i<=ticks;i++) {
      const py=y(i*step);
      svg.append(shape("line",{x1:left,x2:right,y1:py,y2:py,class:"grid"}));
      text(left-9,py+4,tickText(i*step),"end");
    }
    const current=Number(slider.value), px=x(current);
    svg.append(shape("line",{x1:px,x2:px,y1:top-4,y2:bottom,class:"cursor"}));
    sizes.forEach((s,i)=>{
      if (width>=420 || i%2===0) text(x(i),bottom+20,s,"middle");
    });
    for(const b of budgets) {
      const group=shape("g",{class:"cpu-"+b});
      let prev=null;
      for(const [i,n] of sizes.entries()) {
        const c=cell(n,b), v=value(c);
        if (v==null) { prev=null; continue; }
        if(prev!=null) group.append(shape("line",{x1:x(i-1),x2:x(i),y1:y(prev),y2:y(v)}));
        prev=v;
      }
      for(const [i,n] of sizes.entries()) {
        const c=cell(n,b), v=value(c);
        if(v==null) continue;
        const mark=shape("circle",{cx:x(i),cy:y(v),r:i===current?5:3.3});
        const title=shape("title",{});
        title.textContent=stores(n)+" · "+cpus(b)+" · "+display(c);
        mark.append(title); group.append(mark);
      }
      svg.append(group);
    }
    svg.addEventListener("click",event=>{
      const j=(event.clientX-svg.getBoundingClientRect().left-left)/(right-left);
      slider.value=String(Math.round(j*(sizes.length-1)));
      selectPoint();
    });
    chart.replaceChildren(svg);
  }

  function selectPoint() {
    const index=Number(slider.value), n=sizes[index], main=compare(n,1,4);
    q("scale-count").textContent=n;
    slider.setAttribute("aria-valuetext",stores(n));
    q("scale-point").textContent=stores(n)+" · 1 to 4 CPUs";
    const note=main.eligible?"Paired ratio · "+bounds(main.pointwise)+" pointwise interval. "+
      "Four CPUs were faster in "+main.faster_rounds+" of 13 rounds.":"Comparison unavailable.";
    q("scale-summary").replaceChildren(el("div",ratio(main.throughput_ratio),"session-value"),el("p",note));
    const readings=el("dl");
    for(const b of budgets) readings.append(el("dt",cpus(b)),el("dd",display(cell(n,b))));
    const batch=contrasts.find(r=>r.comparison==="batch" && r.zones_to===n && r.cpus_to===4);
    const extra=batch?.eligible
      ? "Throughput ratio for "+n+" vs "+batch.zones_from+" stores at 4 CPUs was "+
        interval(batch)+"."
      : "Choose another batch size to compare throughput after doubling the number of stores.";
    q("scale-budgets").replaceChildren(readings,el("p",extra));
    Array.from(q("scale-table").tBodies[0].rows).forEach((row,i)=>row.classList.toggle("current",i===index));
    plot();
  }

  function show() {
    measures=sample.filter(c=>c.engine===reader.value);
    contrasts=rows.filter(r=>r.engine===reader.value);
    const file=reader.value.endsWith("-cog")?"a tiled cloud-optimized GeoTIFF":
      reader.value==="skarve-skv"?"a compiled SKV file":"the original striped GeoTIFF";
    q("scale-note").textContent="Reads "+file+". CPU counts set the available budget. A reader can use fewer.";
    q("scale-heading").textContent=speed?"Stores per second":"Milliseconds per batch";
    q("scale-rate").setAttribute("aria-pressed",String(speed));
    q("scale-ms").setAttribute("aria-pressed",String(!speed));
    table(); selectPoint();
  }
  reader.addEventListener("change",show);
  slider.addEventListener("input",selectPoint);
  q("scale-rate").addEventListener("click",()=>{ speed=true; show(); });
  q("scale-ms").addEventListener("click",()=>{ speed=false; show(); });
  q("scale-export").addEventListener("click",()=>download("scaling",contrasts));
  new ResizeObserver(plot).observe(chart);
  return show;
}
