"use strict";
(() => {
  const q = id => document.getElementById(id);
  const el = (tag, text, cls) => {
    const node = document.createElement(tag);
    if (text != null) node.textContent = text;
    if (cls) node.className = cls;
    return node;
  };
  const makeButton = (text, fn, cls) => {
    const b = el("button", text, cls);
    b.type = "button";
    b.addEventListener("click", fn);
    return b;
  };
  const setLink = (node, url) => {
    if (!url.startsWith("https://github.com/FlorentCf/skarve/")) throw Error("Unexpected data link");
    node.href = url;
    node.target = "_blank";
    node.rel = "noopener noreferrer";
    return node;
  };
  const unpack = table => table.rows.map(values => Object.fromEntries(table.columns.map((key,i) => [key,values[i]])));
  const data = JSON.parse(q("observations").textContent);
  const base = "https://github.com/FlorentCf/skarve/";
  const root = base + "blob/codex/competitive-evaluation/benchmarks/competitive/";
  const primaryPage=root+"tables/"+(data.recheck?"RECHECK_":"")+"PRIMARY.md";
  const exportRoot=root+(data.recheck?"data/recheck/export/":"data/export/");
  const directory = root.replace("/blob/", "/tree/");
  const series = data.series;
  const cells = unpack(data.cells), pairs = unpack(data.pairs), costs = unpack(data.costs);
  const decisions = unpack(data.decisions), scenarios = unpack(data.all_in);
  const answers = unpack(data.host_answers);
  const strongest = unpack(data.strongest);
  const paybacks = unpack(data.payback);
  const replications = pairs.filter(p => ["temporal","full"].includes(series[p.series].study));
  const cellKey = (row,engine) => [row.series,row.case,row.cpus,engine].join("/");
  const cellsById = new Map(cells.map(c => [cellKey(c,c.engine), c]));
  const indexed = new Map(scenarios.map(c => [cellKey(c,c.target),c]));
  const indexPrices = new Map(costs.map(c => [cellKey(c,c.target),c]));
  const cols = data.reserved.comparators;
  const labels = {
    "exact-feature":"exactextract · feature", "exact-raster":"exactextract · raster",
    "gdal-feature":"GDAL · feature", "gdal-raster":"GDAL · raster", "terrio":"Terrio",
    "cogzilla":"Cogzilla", "exactextractr":"exactextractr", "terra":"terra",
    "cogzilla-parts":"Cogzilla · partitioned", "cbr":"cbr · R",
    "controlledburn-rs":"controlledburn · Rust 0.3.2", "controlledburn-033":"controlledburn · Rust 0.3.3",
    "skarve":"Skarve direct", "skarve-skv":"Skarve SKV", "skarve-rsi":"Skarve RSI",
    "skarve-skv-128":"SKV · 128 px", "skarve-skv-64":"SKV · 64 px",
    "skarve-skv-128d":"SKV · 128 px, delta", "skarve-skv-256d":"SKV · 256 px, delta",
    "skarve-skv-128d1":"SKV · 128 px, delta, group 1", "skarve-skv-128d20":"SKV · 128 px, delta, group 20",
    "skarve-skv-128r20":"SKV · 128 px, delta, row group 20", "skarve-skv-64r20":"SKV · 64 px, delta, row group 20",
    "terrio-cli":"Terrio · native command",
    "terrio-reducer":"Terrio · ZonalReducer",
    "zonal-r":"zonal · R", "geohalo":"GeoHalo", "geohalo-ram":"GeoHalo · RAM",
    "geohalo-npz":"GeoHalo · NPZ", "extractrs-ram":"extractrs · RAM",
    "skarve-https-default":"Skarve · HTTPS baseline", "skarve-https-tuned":"Skarve · HTTPS tuned",
    "cogzilla-blocks":"Cogzilla · block batches",
    "skarve-preload":"Skarve direct · pandas loaded", "skarve-preload-skv":"Skarve SKV · pandas loaded",
    "gdal-feature-rows":"GDAL · feature · OGR rows", "gdal-raster-rows":"GDAL · raster · OGR rows",
    "skarve-xarray":"Skarve · xarray", "skarve-dask":"Skarve · Dask",
    "xarray-feature":"exactextract · xarray · feature", "xarray-raster":"exactextract · xarray · raster",
    "dask-feature":"exactextract · Dask · feature", "dask-raster":"exactextract · Dask · raster",
    "cpp-feature":"C++ exactextract · feature", "cpp-raster":"C++ exactextract · raster",
    "cpp-parallel":"C++ exactextract · parallel", "cpp-parallel-small":"C++ exactextract · parallel, 1M",
    "prefix-map":"Row prefixes · mapped", "prefix-direct":"Row prefixes · direct",
    "prefix-direct-cog":"Row prefixes · from COG",
    "prefix-ram":"Row prefixes · fresh RAM", "terrio-lazy":"Terrio · lazy",
    "skarve-memory":"Skarve · decode to RAM",
    "geos-grid":"GEOS grid", "terra-latest-grid":"terra · current planar",
    "terra-latest":"terra · current", "sedonadb":"SedonaDB", "rasterio":"Rasterio",
    "raptor":"Beast Raptor", "raptor-flat":"Beast Raptor · repacked", "sedona-spark":"Sedona · local Spark",
    "sedonadb-flat":"SedonaDB · repacked", "rasterio-flat":"Rasterio · repacked",
    "numpy-integral":"NumPy · integral image","numpy-direct":"NumPy · on demand"
  };
  const engineName = e => labels[e] || e;
  const state = {view:"verdicts",target:"skarve",cpus:4,case:"three",rival:"exact-feature",page:0,queries:10};
  const views = {cells, pairs, costs};
  const form = q("filters");
  const controls = Array.from(form.querySelectorAll("input,select"));
  const selection = {};
  const pageSize = 40;
  const nf = new Intl.NumberFormat("en-US",{maximumFractionDigits:2});
  const number = x => x==null || !Number.isFinite(x) ? "—" :
    x!==0 && Math.abs(x)<.01 ? x.toExponential(2) : nf.format(x);
  const ms = x => x==null ? "—" : number(x)+" ms";
  const mib = x => x==null ? "—" : number(x/(1024*1024))+" MiB";
  // Match the endpoints' precision to keep rounded estimates inside their interval.
  const ratio = v => v == null ? "—" : String(Number(v.toPrecision(4)))+"×";
  const bounds = a => a ? a.map(v => String(Number(v.toPrecision(4)))).join(" – ") : "—";
  const words = {win:"Win",loss:"Loss",inconclusive:"Inconclusive",equivalent:"Equivalent",excluded:"Excluded",descriptive:"Descriptive",ok:"Passed",timeout:"Timeout",failed:"Failed",invalid:"Invalid",unsupported:"Unsupported","different definition":"Other rule"};
  const text = s => words[s] || s;
  const cleanCPU = a => a.machine.split(" • ").find(x => /intel|amd|xeon|epyc/i.test(x))?.replace(/^Host /,"").replace(/\(R\)|\s+\d+-Core Processor/gi,"").replace("PLATINUM","Platinum").replace("INTEL","Intel").replace("XEON","Xeon") || a.machine;
  const source = a => a.source.startsWith("data/") || a.location==="Local" ? directory+a.source : a.source;
  const getCell = row => cellsById.get(cellKey(row,row.target || row.engine));
  const otherCell = row => cellsById.get(cellKey(row,row.rival || row.alternative));
  const label = c => c.boundary==="reuse" ? c.label : data.short[c.case] || c.label;
  const fresh = c => ["cold","cli","cli-geojson","belgium-process","belgium-compute","http","http-tuned","live-s3"].includes(c.boundary);
  const clock = c => [data.clocks[c.boundary],c.transport?.replaceAll("_"," "),c.cache?c.cache+" OS cache":null,
    c.rtt_ms==null ? null : c.rtt_ms+" ms delay"].filter(Boolean).join(" · ");
  const scope = (a,c) => a.title+" · "+clock(c)+" · "+c.cpus+" CPU"+(c.cpus===1?"":"s");
  q("candidate").append("Engine ",el("code",data.candidate.slice(0,7)));
  q("edition").textContent="Independent comparison · "+(data.recheck?"v0.5.0 replacement candidate":
    data.release?"initial v0.5.0 candidate":"preliminary build");
  setLink(q("candidate"),base+"commit/"+data.candidate);
  setLink(q("method"),root+"BENCHMARK_METHODOLOGY.md");
  setLink(q("sources"),directory+(data.recheck?"data/recheck":"data/rc"));
  setLink(q("inventory"),root+"COMPETITIVE_LANDSCAPE.md");
  q("accuracy").hidden=!data.release;
  setLink(q("edge-test"),root+"AUDIT.md#a-larger-polygon-can-produce-a-smaller-maximum-in-skarve");
  setLink(q("rank-test"),root+"AUDIT.md#a-balanced-diamond-changes-the-median-and-majority");
  if (data.recheck && !data.pending.length) {
    q("notice").hidden=false;
    q("notice").replaceChildren("Competitive verdicts use the replacement runs. ",
      setLink(el("a","Read the correctness checks and verdict"),root+"RECHECK.md"),
      " · ",setLink(el("a","See the original study"),root+"COMPETITIVE_RESULTS.md"));
  } else if (data.pending.length) {
    q("notice").hidden=false;
    q("notice").textContent="Development view · "+data.pending.length+
      (data.pending.length===1?" study step remains.":" study steps remain.");
  }
  q("scope").textContent="Compare times within one experiment. Confidence intervals are pointwise outside the registered comparison.";

  function download(name,rows) {
    const fields = [...new Set(rows.flatMap(r => Object.keys(r)))];
    function quote(value) {
      let v = value==null ? "" : typeof value==="object" ? JSON.stringify(value) : String(value);
      if (typeof value==="string" && /^\s*[-+=@]/.test(v)) v="'"+v;
      return '"'+v.replace(/"/g,'""')+'"';
    }
    const chunks = [fields.map(quote).join(",")+"\r\n"];
    rows.forEach(row => chunks.push(fields.map(key => quote(row[key])).join(",")+"\r\n"));
    const url = URL.createObjectURL(new Blob(chunks,{type:"text/csv;charset=utf-8"}));
    const a=el("a");
    a.href=url;
    a.download="skarve-"+name+"-"+data.candidate.slice(0,7)+".csv";
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url),2000);
  }

  const svgNS = "http://www.w3.org/2000/svg";
  function shape(tag,options) {
    const node=document.createElementNS(svgNS,tag);
    for(const [k,v] of Object.entries(options)) node.setAttribute(k,v);
    return node;
  }
  function mark(kind) {
    const icon=shape("svg",{viewBox:"0 0 16 16","aria-hidden":"true",class:"sign"});
    const d = {win:"M8 14V2M3 7l5-5 5 5",loss:"M8 2v12M3 9l5 5 5-5",equivalent:"M2 5h12M2 11h12",inconclusive:"M2 8h12"};
    icon.append(shape("path",{d:d[kind],fill:"none",stroke:"currentColor","stroke-width":1.8,"stroke-linecap":"round","stroke-linejoin":"round"}));
    return icon;
  }
  function intervalChart(row) {
    const [lo,hi]=row.simultaneous;
    const plot=shape("svg",{viewBox:"0 0 500 106", role:"img","aria-label":"Median paired ratio "+ratio(row.ratio)+". Simultaneous interval "+bounds(row.simultaneous)});
    const width=Math.max(1,Math.ceil(Math.max(Math.abs(Math.log2(lo)),Math.abs(Math.log2(hi)))*1.12));
    const x = t => 250+204*Math.log2(t)/width;
    const line = (x1,y1,x2,y2,stroke,w=1) => plot.append(shape("line",{x1,y1,x2,y2,stroke,"stroke-width":w}));
    const print = (position,y,title,anchor="middle") => {
      const t=shape("text",{x:position,y,"text-anchor":anchor,fill:"#384e5e","font-size":13});
      t.textContent=title;
      plot.append(t);
    };
    print(12,15,"Favors rival","start");
    print(488,15,"Favors Skarve","end");
    plot.append(shape("rect",{x:x(1/1.05),y:24,width:x(1.05)-x(1/1.05),height:45,fill:"#dde7ec"}));
    line(46,68,454,68,"#9aafb9");
    for(const t of [-1,-.5,0,.5,1]){
      const v=2**(t*width),pos=x(v);
      line(pos,24,pos,70,t===0?"#49616e":"#d4dfe5");
      print(pos,89,ratio(v));
    }
    const stroke={win:"#077160",loss:"#ae4031",equivalent:"#53478a",inconclusive:"#374f64"}[row.verdict];
    line(x(lo),47,x(hi),47,stroke,3);
    for(const edge of [lo,hi]) line(x(edge),39,x(edge),55,stroke,2);
    plot.append(shape("circle",{cx:x(row.ratio),cy:47,r:6,fill:stroke,stroke:"#fff","stroke-width":2}));
    return plot;
  }

  function selectedDecisions() {
    return decisions.filter(p=>p.target===state.target && p.cpus===state.cpus);
  }
  function showReplications(container, row, open) {
    const matches=replications.filter(p=>p.target===row.target && p.rival===row.rival &&
      p.cpus===row.cpus && p.case===row.case);
    if(!matches.length) return;
    const box=el("details",null,"notes repeats");
    box.open=open;
    const head=el("tr"), body=el("tbody"), table=el("table"), headers=el("thead");
    const title="Repeat measurements · "+matches.length+" run"+(matches.length===1?"":"s");
    box.append(el("summary",title));
    const columns=["Runner","Pairs",engineName(row.target),engineName(row.rival),"Paired ratio","95% pointwise interval"];
    for (const name of columns) {
      const th=el("th",name);
      th.scope="col";
      head.append(th);
    }
    let remote=0;
    for (const p of matches) {
      const s=series[p.series], a=getCell(p), b=otherCell(p);
      const tr=el("tr"), th=el("th");
      th.scope="row";
      const where=s.study==="temporal"?(s.worker_receipt?"Fresh runner":"Same host"):"GitHub "+(++remote);
      th.append(setLink(el("a",where),source(s)),el("span",cleanCPU(s),"caption"));
      tr.append(th,el("td",String(p.n)));
      if (p.n) {
        tr.append(el("td",ms(a.ms)),el("td",ms(b.ms)),el("td",ratio(p.ratio)),el("td",bounds(p.pointwise)));
      } else {
        const why=el("td",b.reason || a.reason || p.reason || "Excluded","caption");
        why.colSpan=4;
        tr.append(why);
      }
      for (const td of tr.querySelectorAll("td:not([colspan])")) td.dataset.column=columns[td.cellIndex];
      body.append(tr);
    }
    headers.append(head);
    table.append(headers,body);
    const region=el("div",null,"scroll");
    region.setAttribute("role","region");
    region.setAttribute("aria-label","Repeat measurements by runner");
    region.tabIndex=0;
    region.append(table);
    box.append(region,el("p","Each row compares median times on one runner. The intervals refer to individual comparisons. Repeats stay separate from the registered verdict.","caption"));
    if (answers.length) {
      const describe = engine => {
        const result = answers.find(r=>r.case===row.case && r.engine===engine);
        const message = !result.eligible ? "excluded in at least one setting" :
          result.identical ? result.successful+" identical tables" :
          result.distinct+" distinct tables in "+result.successful+" answers";
        return engineName(engine)+" · "+message;
      };
      const note=el("p","Across both CPU budgets in the four complete samples, including the initial study, each setting was checked against its own outputs. ","caption");
      note.append(setLink(el("a","Compare output digests"),exportRoot+"host_answers.csv"));
      for (const e of [row.target,row.rival]) note.append(el("br"),describe(e));
      note.classList.add("consistency");
      box.append(note);
    }
    container.append(box);
  }
  function showStrongest(container,row,opened) {
    const group=strongest.find(g=>g.case===row.case && g.cpus===row.cpus && g.target===row.target);
    if(!group || !group.eligible)return;
    const box=el("details",null,"strongest");
    box.open=opened;
    box.append(el("summary","Strongest of "+group.eligible+" eligible external settings · "+
      ratio(group.ratio)+" against "+engineName(row.target)));
    const list=keys=>keys.map(k=>engineName(k)).join(", ");
    const caption=el("p","Minimum paired ratio at "+list(group.minimum_at)+
      ". Simultaneous bounds "+bounds(group.simultaneous)+".");
    box.append(caption,el("p","Possible leaders within those bounds · "+list(group.possible)));
    const note=el("p","Each fixed reader contributes its median paired ratio from the registered stage. "+
      "The smallest lower and upper endpoints bound the minimum. The reader with the lowest median time can differ. ","caption");
    note.append(setLink(el("a","How to read these bounds"),primaryPage+"#the-strongest-eligible-external-setting"));
    box.append(note);
    container.append(box);
  }
  function showDecision(row, buttons) {
    const group=series[row.series], a=getCell(row), b=otherCell(row);
    state.case=row.case; state.rival=row.rival;
    for(const [item,button] of buttons) {
      button.setAttribute("aria-pressed",String(item===row));
      button.closest("tr").querySelector("th").classList.toggle("selected",item.case===row.case);
    }
    const root=q("explain"), summary=el("div",null,"readout"), prose=el("div");
    const title=el("h3",label(a)+" · "+engineName(row.rival));
    const statement=el("p");
    statement.append(el("span",text(row.verdict),"outcome "+row.verdict));
    if(row.n) {
      statement.append(" "+ratio(row.ratio)+" paired ratio, "+row.n+" rounds");
      prose.append(title,statement,el("p",engineName(row.target)+" "+ms(a.ms)+" · "+engineName(row.rival)+" "+ms(b.ms)));
      prose.append(el("p","Adjusted interval "+bounds(row.simultaneous)+" · Pointwise "+bounds(row.pointwise),"caption"));
      const graphic=el("div",null,"plotline");
      graphic.append(intervalChart(row));
      summary.append(prose,graphic);
    } else {
      statement.append(" "+(b.reason || a.reason || row.reason));
      prose.append(title,statement);
      summary.append(prose);
    }
    const lines=el("div",null,"links");
    if (row.triggered) {
      const first=pairs.find(r=>r.case===row.case&&r.target===row.target&&r.rival===row.rival&&r.cpus===row.cpus&&r.stage==="primary");
      prose.append(el("p","Initial 21 pairs "+ratio(first.ratio)+" ["+bounds(first.simultaneous)+"]. Independent rerun shown.","caption"));
    }
    if (row.conflict) prose.append(el("p","The repeat conflicts with the original decision. Keep the primary result.","caption"));
    lines.append(el("span",data.datasets[a.raster]+" · "+a.cpus+" CPU"+(a.cpus===1?"":"s")+" · "+cleanCPU(group),"caption"));
    lines.append(makeButton("See this group",()=>selectView("cells",{series:a.series,workload:a.case,cpus:String(a.cpus)}),"link"));
    if(a.index) lines.append(makeButton("Include build cost",()=>selectView("costs",{series:a.series,workload:a.case,cpus:String(a.cpus)}),"link"));
    lines.append(makeButton("Back to matrix",()=>buttons.get(row).focus(),"link return"));
    const open=!!root.querySelector(".repeats[open]");
    const leadersOpen=!!root.querySelector(".strongest[open]");
    root.replaceChildren(summary,lines);
    showStrongest(root,row,leadersOpen);
    showReplications(root,row,open);
  }

  function renderMatrix() {
    const target=state.target;
    document.querySelectorAll("[data-target]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.target===target)));
    document.querySelectorAll("[data-cpus]").forEach(b=>b.setAttribute("aria-pressed",String(Number(b.dataset.cpus)===state.cpus)));
    const matrix=q("matrix"), legend=q("legend"), rows=selectedDecisions();
    if (!rows.length) {
      q("explain").textContent="The full registered study is required to calculate verdicts.";
      return;
    }
    const methods=target==="skarve-skv" ? [...cols,"skarve"] : cols;
    legend.replaceChildren();
    for (const kind of ["win","loss","inconclusive","equivalent","excluded"]) {
      const count=rows.filter(p=>p.verdict===kind).length;
      const item=el("span");
      const title={win:"wins",loss:"losses",inconclusive:"inconclusive",equivalent:"equivalent",excluded:"excluded"}[kind];
      item.append(el("i",null,"swatch "+kind),el("strong",String(count)),count===1&&kind==="loss"?"loss":count===1&&kind==="win"?"win":title);
      legend.append(item);
    }
    const thead=el("thead"), tr=el("tr"), tbody=el("tbody"), buttons=new Map();
    const names={"exact-feature":"exactextract\nfeature","exact-raster":"exactextract\nraster","gdal-feature":"GDAL\nfeature","gdal-raster":"GDAL\nraster","skarve":"Skarve\ndirect"};
    for (const title of ["Workload",...methods.map(k=>names[k]||engineName(k))]) {
      const th=el("th",title);
      th.style.whiteSpace="pre-line";
      th.scope="col"; tr.append(th);
    }
    thead.append(tr);
    for(const name of data.reserved.workloads) {
      const row=el("tr"), th=el("th",data.short[name]);
      th.scope="row";row.append(th);
      for(const rival of methods) {
        const p=rows.find(p=>p.case===name&&p.rival===rival);
        const box=el("td"), button=makeButton("",()=>{
          showDecision(p,buttons);
          if (matchMedia("(max-width:1070px)").matches) {
            q("explain").focus({preventScroll:true});
            q("explain").scrollIntoView({block:"center"});
          }
        },p.verdict);
        const value=p.n?ratio(p.ratio):otherCell(p).status==="different definition"?"Other rule":"Failed";
        if(p.n) button.append(mark(p.verdict));
        button.append(value);
        button.title=[data.short[name],engineName(p.rival),text(p.verdict),value,p.n?bounds(p.simultaneous):p.reason].join(" · ");
        button.setAttribute("aria-label",button.title);
        button.setAttribute("aria-controls","explain");
        box.append(button);row.append(box);buttons.set(p,button);
      }
      tbody.append(row);
    }
    matrix.replaceChildren(thead,tbody);
    const chosen=rows.find(p=>p.case===state.case&&p.rival===state.rival) || rows.find(p=>p.case===state.case);
    showDecision(chosen,buttons);
  }

  const subtitles={
    cells:["Measurements","All methods, including exclusions. Open a configuration to see accuracy, resources and failure details."],
    pairs:["Paired ratios","A ratio above one favors the first configuration. Each pair uses one host, workload, clock and CPU budget."],
    costs:["Build costs","Compare build plus query time at the selected reuse count. The first cheaper count comes from median costs."]
  };
  function outcome(row){
    if (row.stage==="confirmation" && !row.triggered && row.verdict!=="excluded") return "Recheck only";
    if (row.stage==="primary" && row.triggered) return "Rerun triggered";
    return text(row.status||row.verdict||"Calculated");
  }
  function rowClass(row) {
    const v=row.verdict||row.status;
    if(v==="ok") return "win";
    if(v==="excluded"||v==="different definition")return "excluded";
    if(row.stage==="confirmation"&&!row.triggered || row.stage==="primary"&&row.triggered)return "descriptive";
    return ["win","loss","equivalent","inconclusive","descriptive"].includes(v)?v:"loss";
  }
  function field(row,k) {
    const c=getCell(row), a=series[row.series];
    switch(k) {
      case "engine": return [row.engine,row.target,row.rival,row.alternative].filter(Boolean)
        .map(s=>s+" "+engineName(s)+" "+data.methods[s].project).join(" ").toLowerCase();
      case "study": return a.study;
      case "workload": return c.case;
      case "dataset": return c.raster;
      case "metrics": return data.metrics[c.profile];
      case "semantics": return c.semantics;
      case "cpus": return String(c.cpus);
      case "threads": return c.configured_threads!=null?String(c.configured_threads):c.thread_control==="Default"?"Default":"Other controls";
      case "execution": return c.boundary;
      case "index": return c.index?"Preprocessed":"Direct";
      case "series": return row.series;
      case "status": return outcome(row);
    }
  }
  function displayValue(row,key) {
    const value=field(row,key), c=getCell(row),a=series[row.series];
    switch(key) {
      case "study": return ({replica:"Additional hardware · population",remaining:"Additional hardware · other grids"})[value] || a.title;
      case "workload": return c.label+" ("+c.case+")";
      case "dataset": return data.datasets[value];
      case "execution": return data.clocks[value];
      case "cpus": return value+" CPU"+(value==="1"?"":"s");
      case "threads": return /^\d+$/.test(value)?value+" thread"+(value==="1"?"":"s"):value;
      case "series": return a.title+" · "+cleanCPU(a)+" · "+row.series;
      default: return value;
    }
  }
  function setupFilters(options={}) {
    const view=state.view, rows=views[view];
    q("prep-label").textContent=view==="pairs"?"First method input":"Preprocessing";
    q("threads-label").textContent=view==="cells"?"Thread setting":"First method threads";
    const methods = new Set(rows.flatMap(r=>[r.engine,r.target,r.rival,r.alternative].filter(Boolean)));
    q("engine-list").replaceChildren(...Array.from(methods).sort().map(key=>new Option(engineName(key),key)));
    for(const input of controls) {
      const key=input.name;
      if(input.tagName==="SELECT") {
        const distinct=new Map(rows.map(row=>[field(row,key),displayValue(row,key)]));
        const values=[...distinct].sort((a,b)=>a[1].localeCompare(b[1],"en",{numeric:true}));
        input.replaceChildren(new Option("All",""));
        if (key==="execution") {
          input.append(new Option("Reused processes",":warm"),new Option("Fresh processes",":cold"));
          if (rows.some(r=>getCell(r).cache==="cold")) input.append(new Option("Cold OS cache",":disk"));
        }
        for(const [value,title] of values) input.append(new Option(title,value));
        input.disabled=values.length<=1;
        if(input.disabled && values.length===1)input.options[0].textContent=values[0][1];
      }
      input.value=options[key] || "";
      selection[key]=input.value;
    }
    state.page=0;
    filter();
  }
  function matches(row) {
    for(const [k,v] of Object.entries(selection)) {
      if(!v) continue;
      if (k==="engine") {
        if(!field(row,k).includes(v.trim().toLowerCase()))return false;
      } else if (k==="execution" && v.startsWith(":")) {
        const c = getCell(row);
        if(v===":disk"?c.cache!=="cold":fresh(c)!==(v===":cold")) return false;
      } else if(field(row,k)!==v) return false;
    }
    return true;
  }
  function groupKey(c, splitPreparation) {
    return JSON.stringify([c.series,c.case,c.profile,c.semantics,c.cpus,c.boundary,
      c.cache,c.rtt_ms,c.raster,splitPreparation ? !!c.index : null]);
  }
  function orderMeasurements(rows,metric) {
    const groups=new Map();
    for (const c of rows) {
      const key=groupKey(c,true);
      if (!groups.has(key)) groups.set(key,[]);
      groups.get(key).push(c);
    }
    // Keep ties stable, including all failed or unmeasured configurations.
    const value=c=>c.eligible && Number.isFinite(c[metric]) ? c[metric] : Infinity;
    return Array.from(groups.values()).flatMap(group=>group.sort((a,b)=>{
      const x=value(a),y=value(b);
      return x===y ? 0 : x<y ? -1 : 1;
    }));
  }
  function filter() {
    for(const input of controls) {
      selection[input.name]=input.value;
      input.parentElement.classList.toggle("changed",Boolean(input.value));
    }
    const found=views[state.view].filter(matches);
    state.sort=state.view==="cells" ? q("sort-cells").value : "";
    state.filtered=state.sort ? orderMeasurements(found,state.sort) : found;
    q("order-note").hidden=!state.sort;
    state.page=0;
    draw();
  }

  // Restrict alternatives to a single host, workload, clock, CPU budget and
  // mathematical definition. Filtering the screen must not change this list.
  function priced(row,n) {
    const group=indexed.get(cellKey(row,row.target));
    if(!group) return null;
    const lines=group.priced_all.map(engine=>{
      const key=cellKey(row,engine);
      const cell=cellsById.get(key);
      const price=cell.index ? indexPrices.get(key) : null;
      if(!cell.eligible || (cell.index && !price)) throw Error("Incomplete comparison for "+engine);
      const build=price ? price.build_ms : 0;
      const query=price ? price.indexed_ms : cell.ms;
      return {engine,build,query,total:build+n*query};
    }).sort((a,b)=>a.total-b.total);
    const external=lines.filter(x=>group.alternatives.includes(x.engine));
    const leaders=items=>items.filter(x=>x.total===items[0].total);
    return {lines, best:leaders(lines), rival:leaders(external)};
  }

  function costPlot(row,n) {
    const result=priced(row,n);
    if(!result) return null;
    const {lines,best,rival}=result;
    const compare=new Set([row.target,row.alternative,best[0].engine,rival[0].engine]);
    const visible=lines.filter(x=>compare.has(x.engine));
    const highest=Math.max(...visible.map(x=>x.total));
    const figure=el("figure",null,"cost-plot");
    const unit=n===1?" query":" queries";
    const title=el("figcaption","Average latency · "+number(n)+unit+" per build");
    const key=el("div",null,"price-key");
    key.append(el("span","Build ÷ queries","charge"),el("span","Query time","use"));
    title.append(key);
    figure.append(title);
    for (const x of visible) {
      const line=el("div",null,"price-line");
      line.dataset.engine=x.engine;
      const label=el("span",engineName(x.engine));
      const bar=el("span",null,"price-bar");
      bar.setAttribute("aria-hidden","true");
      for (const [part,value] of [["charge",x.build],["use",n*x.query]]) {
        const zone=el("i",null,part);
        zone.style.width=(100*value/highest)+"%";
        bar.append(zone);
      }
      const value=el("strong",ms(x.total/n));
      line.title=engineName(x.engine)+" · "+ms(x.build)+" build + "+number(n)+" × "+ms(x.query);
      line.append(label,bar,value);
      figure.append(line);
    }
    const names=options=>options.map(x=>engineName(x.engine)).join(", ");
    const note=el("p","Lowest modeled total among "+lines.length+" priced settings · "+names(best)+
      " ("+ms(best[0].total)+").","caption");
    if(names(best)!==names(rival)) note.append(" Lowest non-Skarve alternative · "+names(rival)+
      " ("+ms(rival[0].total)+").");
    figure.append(note);
    return figure;
  }

  function details(row) {
    const wrap=el("div",null,"inline"), meta=series[row.series], c=getCell(row), b=otherCell(row);
    const list=el("dl");
    function add(name,v) {
      if(v==null || v==="—") return;
      const item=el("div");
      item.append(el("dt",name),el("dd",v));
      list.append(item);
    }
    wrap.append(el("h3",c.label));
    wrap.append(el("p",[data.datasets[c.raster],number(c.zones)+(c.zones===1?" zone":" zones"),
      number(c.bands)+(c.bands===1?" band":" bands"),data.metrics[c.profile],c.semantics,clock(c)].join(" · ")));
    for (const id of [row.engine,row.target,row.rival,row.alternative].filter(Boolean)) {
      const method=data.methods[id], p=el("p");
      p.append(el("strong",method.project+" · "+id+" "),document.createTextNode(method.recipe));
      wrap.append(p);
      const settings=cellsById.get(cellKey(row,id));
      if(settings) {
        const n=settings.configured_threads;
        const prefix=n==null?settings.thread_control:n+" thread"+(n===1?"":"s")+" · "+settings.thread_control;
        wrap.append(el("p",prefix+" · "+settings.thread_note,"caption thread-setting"));
      }
    }
    if (fresh(c) && (c.boundary.startsWith("http") || c.boundary==="belgium-compute" || c.boundary==="live-s3")) {
      wrap.append(el("p","A fresh worker ran each call. This clock excludes startup."));
    }
    if (c.boundary === "decoded") {
      wrap.append(el("p","Pixels and geometry were already in memory. The clock includes coverage and the result table. Peak memory includes input setup."));
    }
    if (c.boundary === "reuse") {
      wrap.append(el("p","This clock includes a fresh build for each prepared path and all calls. Verification follows the last query and is timed separately."));
    }
    if (c.boundary === "bundle" || c.boundary === "arrivals") {
      wrap.append(el("p","Count, perimeter, surface and volume are four separate source files. Every measurement includes file opening and any shared coverage preparation."));
    }
    if (row.reason)wrap.append(el("p",row.reason));
    if(state.view==="cells") {
      add("Configuration",row.engine);
      add("Median",ms(c.ms));
      add("Completed",number(c.completed)+" / "+number(c.planned));
      add("Failed or missing slots",number(c.failed));
      if (c.counts?.unavailable) {
        wrap.append(el("p",number(c.counts.unavailable)+" scheduled slots were marked unavailable. These were skipped after an earlier issue."));
      }
      if(c.planned)add("Unusable slots",number(100*c.failed/c.planned)+"%");
      add("95% median interval (ms)",bounds(c.median_interval));
      add(c.boundary==="reuse"?"Session clock":"Query clock",ms(c.compute_ms));
      if (c.boundary==="reuse") {
        add("Calls",number(c.calls));
        add("Build",ms(c.build_ms));
        add("Through first answer",ms(c.first_total_ms));
        add("Verify after use",ms(c.verification_ms));
        add("Built bytes",c.built_bytes==null?null:number(c.built_bytes));
      }
      if (c.opened_ms != null) {
        add("Opening",ms(c.opened_ms));
        add("Through first answer",ms(c.first_total_ms));
        wrap.append(el("p","The first delivered answer includes raster opening. Individual query times start once the reader is ready. SKV and mapped prefixes already exist."));
      }
      add("Client clock",ms(c.client_ms));
      add("CPU time",ms(c.cpu_ms));
      add("Output bytes",c.output_bytes==null?null:number(c.output_bytes));
      add("P95 wall time",ms(c.p95_ms));
      add("Peak RSS",c.rss_mib==null ? null : number(c.rss_mib)+" MiB");
      if(c.pool_start_ms!=null) add("Pool setup",ms(c.pool_start_ms));
      if(c.pool_upper_mib!=null) add("Sum of process peaks",number(c.pool_upper_mib)+" MiB");
      if(c.setup_rss_mib!=null) add("Peak at setup",number(c.setup_rss_mib)+" MiB");
      if(c.pandas_loaded!=null) add("pandas loaded",c.pandas_loaded?"Yes":"No");
      if(c.numpy_loaded!=null) add("NumPy loaded",c.numpy_loaded?"Yes":"No");
      if(c.conversion_ms!=null) {
        if (c.weight_bytes!=null) {
          add("Common weight preparation",ms(c.conversion_ms));
          add("Weight file",mib(c.weight_bytes));
        } else {
          add("Common source conversion",ms(c.conversion_ms));
          add("Source files",number(c.source_files));
          add("Source size",mib(c.source_bytes));
        }
      }
      if (c.cumulative_ms) {
        ["Through count","Through perimeter","Through surface","Through volume"].forEach((label,i)=>{
          add(label,ms(c.cumulative_ms[i]));
        });
      }
      add("Open inputs after call",number(c.open_inputs));
      add("Server RSS",c.server_rss_mib==null?null:number(c.server_rss_mib)+" MiB");
      add("Server CPU",ms(c.server_cpu_ms));
      add("Command time",ms(c.command_ms));
      add("Command CPU",ms(c.command_cpu_ms));
      add("Command RSS",c.command_rss_mib==null?null:number(c.command_rss_mib)+" MiB");
      add("Zones per second",number(c.throughput));
      add("Logical reads",mib(c.logical_read));
      add("Physical reads",mib(c.physical_read));
      add("Server logical reads",mib(c.server_logical_read));
      add("Server physical reads",mib(c.server_physical_read));
      add("HTTP requests",number(c.requests));
      add("HTTP payload",mib(c.transferred));
      add("Service requests",number(c.service_requests));
      add("Service bytes sent",number(c.service_sent));
      add("Service bytes received",number(c.service_received));
      add("First request",ms(c.first_ms));
      add("Later request median",ms(c.next_ms));
      add("Session P95",ms(c.query_p95_ms));
      add("Max absolute error",number(c.max_abs));
      add("Max scaled error",number(c.max_scaled));
      add("Above 1e-9",number(c.tighter));
      add("Above main tolerance",number(c.max_mismatches));
      add("Output slots",number(c.slots));
      add("Distinct output digests",number(c.answer_count));
      if(c.counts) add("Recorded outcomes",Object.entries(c.counts).map(([k,v])=>v+" "+k).join(", "));
      if(c.memory_mib) add("RSS limit",number(c.memory_mib)+" MiB");
    } else if (state.view==="pairs") {
      add("First configuration",row.target);
      add("Second configuration",row.rival);
      add("First median",ms(c.ms));
      add("Second median",ms(b.ms));
      add("Matched rounds",number(row.n));
      add("First was quicker",row.n?row.lower_time_pairs+" of "+row.n:null);
      add("Median paired ratio",ratio(row.ratio));
      add("Second − first, paired",ms(row.paired_saving_ms));
      add("Paired difference, 95% (ms)",bounds(row.saving_pointwise));
      add("Pointwise interval",bounds(row.pointwise));
      add("Adjusted interval",bounds(row.simultaneous));
      if(row.stage==="confirmation")wrap.append(el("p",row.triggered?"This pair qualified for a second-stage decision.":"This rerun is a consistency check. The initial result still governs."));
      if(row.stage==="primary" && row.triggered)wrap.append(el("p","A fresh confirmation block was triggered. See Primary verdicts for the decision."));
      if(row.conflict)wrap.append(el("p","Conflicting stages. The first-stage result is retained."));
      if(row.verdict==="excluded" && (c.reason||b.reason))wrap.append(el("p",[c.reason,b.reason].filter(Boolean).join(" · ")));
      if(row.simultaneous) {
        const diagram=el("div",null,"plotline");
        diagram.append(intervalChart(row));
        wrap.append(diagram);
      }
    } else {
      add("Build",ms(row.build_ms));
      add("Index size",mib(row.bytes));
      add("Source size",mib(row.original));
      add("Indexed query",ms(row.indexed_ms));
      add("Direct query",ms(row.direct_ms));
      add("First cheaper",row.first==null?"Never":number(row.first));
      if (row.paired_range) {
        add("Paired saving per query",ms(row.paired_saving_ms));
        add("Saving interval, 95% (ms)",bounds(row.saving_pointwise));
        add("Paired first cheaper",row.paired_first==null?"Never":number(row.paired_first));
        const [lo,hi]=row.paired_range;
        add("Sensitivity in calls",lo==null?"No crossing":hi==null?number(lo)+" to no crossing":number(lo)+" to "+number(hi));
        wrap.append(el("p","First cheaper uses the two time medians. The sensitivity check uses the paired saving and its pointwise interval, holding the build price fixed."));
      }
      const current=stats(row,state.queries);
      const sensitivity=paybacks.find(r=>r.series===row.series && r.case===row.case &&
        r.cpus===row.cpus && r.target===row.target && r.against==="all");
      if(sensitivity && sensitivity.crossing!=="unavailable") {
        const range=(a,b)=>a==null?"No crossing":b==null?number(a)+" to no crossing":number(a)+" to "+number(b);
        add("First cheaper than all direct readers",sensitivity.first==null?"Never":number(sensitivity.first));
        add("Fixed build, calls",range(sensitivity.earliest,sensitivity.latest));
        add("Varying build, calls",range(sensitivity.earliest_with_builds,sensitivity.latest_with_builds));
        const info=el("p",null,"payback-note");
        info.append("These ranges compare SKV with the fastest eligible direct reader, including Skarve. They use simultaneous bounds on stage-one time medians. Varying the build uses the three observed prices. ",
          setLink(el("a","How to read payback"),primaryPage+"#how-uncertain-is-payback"));
        wrap.append(info);
      }
      add("With index at "+number(state.queries),ms(current.indexed_total_ms));
      add("Direct at "+number(state.queries),ms(current.direct_total_ms));
      add("By build",row.by_build.map(x=>x==null?"Never":number(x)).join(" / "));
      add("First observed crossing",row.first_observed==null?"None in "+row.observed_n:number(row.first_observed));
      add("Saving at "+row.observed_n+" queries",ms(row.saving_at_n));
      const extra=indexed.get(cellKey(row,row.target));
      if(extra) {
        wrap.append(costPlot(row,state.queries));
        const window = extra.first==null ? "Never" : (extra.last==null ? "From "+number(extra.first) : number(extra.first)+" to "+number(extra.last));
        add("Cheaper than all priced rivals",window);
        const all = extra.first_all==null ? "Never" : (extra.last_all==null ?
          "From "+number(extra.first_all) : number(extra.first_all)+" to "+number(extra.last_all));
        add("Including other Skarve settings",all);
        wrap.append(el("p","Against all priced non-Skarve alternatives in this group, excluding the target. "+extra.alternatives.map(engineName).join(", ")+"."));
        if(extra.unpriced_all.length) wrap.append(el("p","No matched build cost for "+extra.unpriced_all.join(", ")+"."));
      }
      wrap.append(el("p",row.cost_scope+"."));
    }
    const links=el("div",null,"links");
    links.append(setLink(el("a","Source records"),source(meta)),setLink(el("a","Benchmark code"),base+"tree/"+meta.driver+"/benchmarks"));
    if(meta.review) links.append(setLink(el("a","Artifact review"),meta.review));
    wrap.append(list,el("p",meta.title+" · "+cleanCPU(meta)+" · "+row.series,"caption"),links);
    return wrap;
  }

  const headings={
    cells:["Configuration","Result","Median (ms)","P95 (ms)","CPU (ms)","Peak MiB","Zones/s","Max error¹","Pairs²"],
    pairs:["First / second","Result","First (ms)","Second (ms)","Ratio","95% interval","Adjusted interval","Pairs"],
    costs:["Index / alternative","First cheaper","Build (ms)","File MiB","Indexed (ms)","Direct (ms)","Indexed total","Direct total","Saving"]
  };
  const hints={
    cells:"¹ Scaled by max(1, |reference|). Established suite rows report absolute errors in the details. ² Completed calls out of planned rounds. Other rules have no fractional speed verdict. A dash means unmeasured or unavailable. Fresh workers can have a warm OS cache.",
    pairs:"Ratio is the median of second time divided by first time per round. Intervals outside the primary experiment are descriptive. A recheck cannot overturn an established result.",
    costs:"Times use median costs. The first cheaper count requires a strictly lower total. Expand a row for observed crossings, build sensitivity and competition with other indexes. No storage, upload or update fees are included."
  };
  const stats=(row,n) => ({queries:n,indexed_total_ms:row.build_ms+n*row.indexed_ms,
    direct_total_ms:n*row.direct_ms,saving_ms:n*(row.direct_ms-row.indexed_ms)-row.build_ms});
  function exportScenario(row) {
    const result=priced(row,state.queries);
    const names=items=>items.map(x=>x.engine).join(" | ");
    return {...row,...stats(row,state.queries),
      priced_count:result?.lines.length,lowest_priced:result && names(result.best),
      lowest_priced_total_ms:result?.best[0].total,
      lowest_non_skarve_alternative:result && names(result.rival),
      lowest_non_skarve_alternative_total_ms:result?.rival[0].total};
  }
  function displayRow(row,body,id) {
    const tr=el("tr",null,"row"),th=el("th");
    th.scope="row";
    function td(value,cls="num") {
      const col=el("td",null,cls);
      col.append(value);tr.append(col);
      return col;
    }
    const button=makeButton(engineName(row.engine||row.target),()=>{
      const open=button.getAttribute("aria-expanded")==="true";
      button.setAttribute("aria-expanded",String(!open));
      tr.classList.toggle("open",!open);
      if(open) {
        q(id).remove();
        button.removeAttribute("aria-controls");
      } else {
        const more=el("tr",null,"detail"), box=el("td");
        more.id=id;
        box.colSpan=headings[state.view].length;
        box.append(details(row));more.append(box);
        tr.after(more);button.setAttribute("aria-controls",id);
      }
    });
    button.setAttribute("aria-expanded","false");
    th.append(button);
    if(row.rival||row.alternative)th.append(el("span",engineName(row.rival||row.alternative),"secondary"));
    else th.append(el("span",row.index?"Preprocessed":"Direct","secondary"));
    if(state.view!=="costs")th.append(el("span",outcome(row),"compact"));
    tr.append(th);
    if(state.view==="cells") {
      td(el("span",outcome(row),"status "+rowClass(row)),"");
      for (const k of ["ms","p95_ms","cpu_ms","rss_mib","throughput","max_scaled"])td(number(row[k]));
      td(row.completed+" / "+row.planned);
    } else if (state.view==="pairs") {
      td(el("span",outcome(row),"status "+rowClass(row)),"");
      td(number(getCell(row).ms));td(number(otherCell(row).ms));
      td(ratio(row.ratio));td(bounds(row.pointwise));td(bounds(row.simultaneous));td(number(row.n));
    } else {
      const t=stats(row,state.queries);
      td(row.first==null?"Never":number(row.first));
      td(number(row.build_ms));td(number(row.bytes/(1024*1024)));
      td(number(row.indexed_ms));td(number(row.direct_ms));
      td(ms(t.indexed_total_ms));td(ms(t.direct_total_ms));
      td(el("strong",ms(t.saving_ms),t.saving_ms<0?"negative":"positive"));
    }
    body.append(tr);
  }

  function draw(keepOpen=false) {
    const scroll=q("results-box");
    const open=keepOpen ? new Set(Array.from(scroll.querySelectorAll("tr.detail"),el=>el.id)) : null;
    const {scrollTop,scrollLeft}=scroll;
    const list=state.filtered, length=list.length, maxPage=Math.ceil(length/pageSize);
    const from=pageSize*state.page, to=Math.min(length,from+pageSize);
    q("download").disabled=!length;
    q("count").textContent=length?number(from+1)+"–"+number(to)+" of "+number(length)+" results":"No results";
    q("prev").disabled=!state.page;
    q("next").disabled=state.page+1>=maxPage;
    q("page").textContent=length?number(state.page+1)+" / "+number(maxPage):"0 / 0";
    q("empty").hidden=!!length;
    q("results-box").hidden=!length;
    q("footnote").textContent=hints[state.view];
    const head=el("thead"), columns=el("tr"), body=el("tbody");
    headings[state.view].forEach((h,i)=>{
      const th=el("th",h,i>1||(i===1&&state.view==="costs")?"num":"");
      th.scope="col";columns.append(th);
    });
    head.append(columns);
    let last=null;
    for(let i=from;i<to;i++) {
      const row=list[i],c=getCell(row),s=series[row.series];
      const key=groupKey(c,!!state.sort);
      if(key!==last) {
        const tr=el("tr",null,"group"),th=el("th"),d=el("div");
        th.colSpan=headings[state.view].length;
        d.append(c.label+" · "+data.datasets[c.raster]+" · "+data.metrics[c.profile]+" · "+c.semantics);
        if (state.sort) d.append(c.index ? " · Preprocessed" : " · Direct");
        d.append(el("br"),el("span",scope(s,c)+" · "+cleanCPU(s)+" · "+s.location+" · "+row.series));
        th.append(d);tr.append(th);body.append(tr);
        last=key;
      }
      displayRow(row,body,"details-"+i);
      if(open?.has("details-"+i)) body.lastElementChild.querySelector("button").click();
    }
    q("results").dataset.view=state.view;
    q("results").replaceChildren(head,body);
    scroll.scrollLeft=keepOpen?scrollLeft:0;
    scroll.scrollTop=keepOpen?scrollTop:0;
  }

  const showSession = setupSessionView({data,q,el,shape,labels,engineName,number,ms,ratio,bounds,download,
    setLink,source,root});
  const showMix = setupMixView({data,q,el,engineName,number,ms,mib,download,
    setLink,source,root,cleanCPU,series});
  const showScaling = setupScalingView({rows:unpack(data.scaling),cells,q,el,shape,engineName,number,ms,
    bounds,download,setLink,source,root,series});
  setupControls({data,q,el,shape,engineName,number,ms,mib,ratio,bounds,download,setLink,base,unpack});
  function selectView(view,settings) {
    const verdicts=view==="verdicts";
    const sessions=view==="sessions";
    const mix=view==="mix";
    const scaling=view==="scaling";
    const previous=state.view;
    state.view=view;
    document.querySelectorAll("nav button").forEach(b=>{
      if(b.dataset.view===view)b.setAttribute("aria-current","page");
      else b.removeAttribute("aria-current");
    });
    q("primary").hidden=!verdicts;
    q("data-view").hidden=verdicts||sessions||mix||scaling;
    q("sessions").hidden=!sessions;
    q("mix").hidden=!mix;
    q("scaling").hidden=!scaling;
    q("scenario").hidden=view!=="costs";
    q("sort-label").hidden=view!=="cells";
    if(scaling) {
      showScaling();
    } else if(mix) {
      showMix();
    } else if(sessions) {
      showSession();
    } else if(verdicts) {
      renderMatrix();
    } else {
      q("view-title").textContent=subtitles[view][0];
      q("subtitle").textContent=subtitles[view][1];
      q("filters").elements.status.parentElement.hidden=view==="costs";
      const preserve=Object.hasOwn(views,previous) ? {...selection,status:""} : {};
      if(view==="costs")preserve.index="";
      setupFilters(settings||preserve);
    }
    if(settings) {
      q("main").focus({preventScroll:true});
      q("main").scrollIntoView({block:"start"});
    }
  }
  for(const button of document.querySelectorAll("nav button"))
    button.addEventListener("click",()=>selectView(button.dataset.view));
  for(const button of document.querySelectorAll("#primary .segment button")) {
    button.addEventListener("click",()=>{
      if(button.dataset.target) state.target=button.dataset.target;
      else state.cpus=Number(button.dataset.cpus);
      renderMatrix();
    });
  }
  form.addEventListener("submit",event=>event.preventDefault());
  form.addEventListener("input",filter);
  q("sort-cells").addEventListener("change",filter);
  q("reset").addEventListener("click",()=>{q("sort-cells").value="";setupFilters()});
  q("empty-reset").addEventListener("click",()=>{setupFilters();form.elements.engine.focus()});
  q("prev").addEventListener("click",()=>{state.page--;draw()});
  q("next").addEventListener("click",()=>{state.page++;draw()});
  q("decision-export").addEventListener("click",()=>download("verdicts",selectedDecisions()));
  q("download").addEventListener("click",()=>download(state.view,state.view==="costs"?
    state.filtered.map(exportScenario):state.filtered));
  function changeQueries(v){
    state.queries=v;
    q("range").value=String(Math.log10(v)*100);
    q("range").setAttribute("aria-valuetext",number(v)+" queries");
    draw(true);
  }
  q("uses").addEventListener("input",()=>{
    if(q("uses").validity.valid&&q("uses").value)changeQueries(Number(q("uses").value));
  });
  q("uses").addEventListener("change",()=>{q("uses").value=String(state.queries)});
  q("range").addEventListener("input",()=>{
    const v=Math.round(10**(Number(q("range").value)/100));
    q("uses").value=String(v);
    changeQueries(v);
  });
  q("range").setAttribute("aria-valuetext","10 queries");
  selectView("verdicts");
})();
