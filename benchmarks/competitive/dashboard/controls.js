"use strict";

function setupControls({data,q,el,shape,engineName,number,ms,mib,ratio,bounds,download,setLink,base,unpack}) {
  if (!data.controls?.reopens || !data.controls.footprint) return;
  const [http,comparisons,cells,steps]=["reopens","reopen_pairs","footprint","footprint_pairs"]
    .map(k=>unpack(data.controls[k]));
  for (const [prefix,rows] of [["open",http],["foot",cells]]) {
    q(prefix+"-jump").hidden=false;
    q(prefix+"-study").hidden=false;
    setLink(q(prefix+"-source"),base+"actions/runs/"+rows[0].run);
  }

  function table(id,columns) {
    const head=el("thead"), row=el("tr"), body=el("tbody");
    for (const title of columns) {
      const col=el("th",title);
      col.scope="col"; row.append(col);
    }
    head.append(row);
    q(id).replaceChildren(head,body);
    return body;
  }
  function line(body,key,values) {
    const row=el("tr"), first=el("th",key);
    first.scope="row"; row.append(first);
    for (const v of values) row.append(el("td",v));
    body.append(row);
    return row;
  }

  if (data.controls.versions) {
    const versions=unpack(data.controls.versions);
    const {original_sha:old,replacement_sha:next,processor,run,reps}=versions[0];
    const commit=(sha,label)=>setLink(el("a",label+" "+sha.slice(0,7)),base+"commit/"+sha);
    q("version-host").append(commit(old,"Original")," · ",commit(next,"New")," · ",processor," · ",
      setLink(el("a","Public run"),base+"actions/runs/"+run));
    q("version-jump").hidden=false;
    q("version-study").hidden=false;

    // Hold the log scale fixed across CPU settings. The centre is exactly 1×.
    const span=Math.max(.125,...versions.flatMap(r=>(r.pointwise||[]).map(x=>Math.abs(Math.log2(x))))) * 1.08;
    const project=x=>(50+50*Math.log2(x)/span)+"%";
    const axis=el("span",null,"ratio-axis");
    for (const x of [-span,0,span]) axis.append(el("span",ratio(2**x)));
    function glyph(r) {
      const plot=shape("svg",{"aria-hidden":"true",focusable:"false"});
      plot.append(shape("line",{class:"parity",x1:"50%",x2:"50%",y1:0,y2:26}),
        shape("line",{class:"range",x1:project(r.pointwise[0]),x2:project(r.pointwise[1]),y1:13,y2:13}),
        shape("circle",{cx:project(r.ratio),cy:13,r:4.5}));
      return plot;
    }
    const selected=()=>versions.filter(r=>r.cpus===Number(q("version-cpu").value));
    function compareBuilds() {
      const rows=selected();
      const body=table("version-table",["Workload","Original","New","Original / new",
        "Paired ratio","95% interval","Saved","New faster","Same digest"]);
      const chart=q("version-table").tHead.rows[0].cells[3];
      chart.setAttribute("aria-label","Original time divided by new time");
      chart.replaceChildren(axis);
      const counters=table("version-control",["Workload","Original first","New first","Client ms",
        "CPU ms","Peak MiB","Logical MiB","Physical MiB"]);
      const n=rows.filter(r=>r.n===reps).length;
      q("version-fact").textContent=n+" of "+rows.length+" workloads passed all checks at "+
        q("version-cpu").selectedOptions[0].textContent+". Each complete row compares "+reps+" pairs.";
      for (const r of rows) {
        const name=data.short[r.case];
        if (!r.n) {
          const status=k=>Object.entries(r.status[k]).map(([s,count])=>count+" "+s).join(", ");
          for (const t of [body,counters]) {
            const tr=line(t,name,["Excluded · Original "+status("original")+" · New "+status("replacement")]);
            tr.cells[1].colSpan=t.parentElement.tHead.rows[0].cells.length-1;
            tr.classList.add("missing");
          }
          continue;
        }
        const tr=line(body,name,[ms(r.original_ms),ms(r.replacement_ms),null,ratio(r.ratio),
          bounds(r.pointwise),ms(r.paired_saving_ms),r.lower_time_pairs+"/"+r.n,r.identical+"/"+r.n]);
        const mobileAxis=axis.cloneNode(true);
        mobileAxis.setAttribute("aria-hidden","true");
        tr.cells[3].append(mobileAxis,glyph(r));
        const values=(key,scale=1)=>["original","replacement"].map(k=>{
          const v=r[k+"_"+key];
          return v==null?"—":number(v/scale);
        }).join(" / ");
        const control=line(counters,name,[ratio(r.original_first_ratio)+" ("+r.original_first+")",
          ratio(r.replacement_first_ratio)+" ("+(r.n-r.original_first)+")",values("client_ms"),
          values("cpu_ms"),values("rss_mib"),values("logical_read",2**20),values("physical_read",2**20)]);
        for (const row of [tr,control]) {
          const labels=row.closest("table").tHead.rows[0].cells;
          for (const cell of row.querySelectorAll("td")) {
            const label=labels[cell.cellIndex];
            cell.dataset.field=label.getAttribute("aria-label")||label.textContent;
          }
        }
      }
    }
    q("version-export").addEventListener("click",()=>download("versions",selected()));
    q("version-cpu").addEventListener("change",compareBuilds);
    compareBuilds();
  }

  if (data.controls.band_cells) {
    const [trials,ratios,builds]=["band_cells","band_pairs","band_builds"].map(k=>unpack(data.controls[k]));
    const names={
      brussels_20_three:"Brussels · 3 km",brussels_20_thirty:"Brussels · 30 km",
      brussels_20_stores:"Brussels · 256 stores",landsat:"Landsat · 4 bands",
      weather:"Weather · 15 zones",stack:"Synthetic · 4096²"
    };
    const labels={direct:"Direct TIFF",default:"Default SKV",band256:"256 px",band128:"128 px",band64:"64 px",
      delta256:"256 px · delta",delta128:"128 px · delta",row128:"128 px · delta · grouped",row64:"64 px · delta · grouped"};
    const file=q("band-case"), selection=q("band-selection"), cpu=q("band-cpu"), uses=q("band-uses");
    setLink(q("band-source"),base+"actions/runs/"+trials[0].run);
    q("band-jump").hidden=false;
    q("band-study").hidden=false;
    for (const id of new Set(trials.map(r=>r.case))) file.add(new Option(names[id],id));
    let downloadRows=[];
    function showBands() {
      const count=uses.valueAsNumber, valid=uses.validity.valid && Number.isSafeInteger(count);
      q("band-export").disabled=!valid;
      q("band-wrap").hidden=!valid;
      uses.setAttribute("aria-invalid",String(!valid));
      if (!valid) {
        q("band-fact").textContent="Enter a whole number from 1 to 1,000,000.";
        return;
      }
      const match=r=>r.case===file.value && r.selection===selection.value && r.cpus===Number(cpu.value);
      const compare=ratios.filter(r=>match(r) && r.other==="direct");
      downloadRows=trials.filter(match).map(r=>{
        const p=compare.find(x=>x.target===r.method);
        const b=builds.find(x=>x.raster===r.raster && x.cpus===r.cpus && x.method===r.method);
        const total=r.eligible?(r.build_ms??0)+count*r.ms:null;
        return {...r,calls:count,total_ms:total,first_cheaper:p?.first_cheaper??null,direct_over_query:p?.ratio??null,
          pointwise:p?.pointwise??null,n:p?.n??null,chunk_edge:b?.chunk_edge,predictor:b?.predictor,
          layout:b?.payload_layout,stored_band_group:b?.band_group,build_status:b?.statuses};
      }).sort((a,b)=>(a.total_ms??Infinity)-(b.total_ms??Infinity));
      const good=downloadRows.filter(r=>r.eligible), max=Math.max(0,...good.map(r=>r.total_ms));
      const best=good.filter(r=>r.total_ms===good[0].total_ms).map(r=>labels[r.method]);
      const def=downloadRows.find(r=>r.method==="default");
      const profile=def.chunk_edge ? " Default layout · "+def.chunk_edge+" px, "+
         (def.predictor==="none"?"no predictor":"byte delta")+", "+
         (def.layout==="band"?"independent bands":"grouped rows")+"." : "";
      const summary=best.length?"Lowest estimate at "+number(count)+(count===1?" call":" calls")+
        " · "+best.join(", ")+" at "+ms(good[0].total_ms)+". ":"";
      q("band-fact").textContent=summary+good.length+" of "+downloadRows.length+" settings passed."+profile;
      const columns=["Reader","Total","Build","Disk","Query","Direct / reader","95% interval","Payback"];
      const body=table("band-table",columns);
      for (const r of downloadRows) {
        const direct=r.method==="direct";
        const values=r.eligible?[ms(r.total_ms),direct?"—":ms(r.build_ms),direct?"—":mib(r.bytes),ms(r.ms),
           direct?"Reference":ratio(r.direct_over_query),bounds(r.pointwise),
           direct || !r.n?"—":r.first_cheaper==null?"Never":number(r.first_cheaper)]:
           ["Excluded","—","—","—","—","—","—"];
        const tr=line(body,labels[r.method],values);
        for(let i=1;i<tr.cells.length;i++) tr.cells[i].dataset.field=columns[i];
        if(direct) tr.className="reference";
        if(r.eligible && max>0) {
          const bar=el("span",null,"latency-bar");
          bar.style.width=100*r.total_ms/max+"%";
          tr.cells[1].append(bar);
        }
      }
    }
    function choices() {
      const prior=selection.value||"all", here=trials.filter(r=>r.case===file.value);
      selection.replaceChildren();
      for (const id of ["all","last","first","spread"]) {
        const sample=here.find(r=>r.selection===id);
        const title=sample.bands?sample.bands.join(", "):"All "+(sample.case==="landsat"?4:20);
        selection.add(new Option(title,id));
      }
      selection.value=prior;
      showBands();
    }
    file.addEventListener("change",choices);
    selection.addEventListener("change",showBands);
    cpu.addEventListener("change",showBands);
    uses.addEventListener("input",showBands);
    q("band-export").addEventListener("click",()=>download("layouts",downloadRows));
    choices();
  }

  let remoteRows;
  function showHTTP() {
    const delay=Number(q("open-delay").value), policy=q("open-policy").value;
    const clock=q("open-clock").value, isOpen=clock.startsWith("open_");
    const prefix=isOpen?clock.slice(0,-2):"";
    const matches=r=>r.delay===delay && r.boundary===policy;
    const rows=http.filter(matches).sort((a,b)=>(a[clock]??Infinity)-(b[clock]??Infinity));
    const pairs=comparisons.filter(r=>matches(r) && r.target==="skarve" && r.clock===clock);
    const good=rows.filter(r=>r.eligible);
    const max=Math.max(0,...good.map(r=>r[clock]));
    const hits=good.filter(r=>r[prefix+"zero_requests"]===r.reps).map(r=>engineName(r.engine));
    const transfer=isOpen?(hits.length?"No requests in any measured round for "+hits.join(", ")+"."
        :"Every eligible method requested data in at least one measured round.")
        :"Requests and bytes cover all three opens.";
    q("open-coverage").textContent=good.length+" of "+rows.length+" settings passed · "+
      rows[0].reps+" paired rounds. "+transfer;
    const labels=["Reader","Median time","Requests","Body","Time / direct","95% interval"];
    if(isOpen) labels.push("Zero requests");
    const body=table("open-table",labels);
    remoteRows=[];
    for(const r of rows) {
      const ref=r.engine==="skarve", p=pairs.find(other=>other.other===r.engine);
      const values=r.eligible ? [ms(r[clock]),number(r[prefix+"total_requests"]),mib(r[prefix+"body_bytes"]),
        ref?"Reference":ratio(p?.ratio),bounds(p?.pointwise)] : ["Excluded","—","—","—","—"];
      if(isOpen) values.push(r.eligible?r[prefix+"zero_requests"]+" / "+r.reps:"—");
      const tr=line(body,engineName(r.engine),values);
      for (let i=1;i<tr.cells.length;i++) tr.cells[i].dataset.field=labels[i];
      if(ref) tr.className="reference";
      if(r.eligible && max>0) {
        const bar=el("span",null,"latency-bar");
        bar.style.width=100*r[clock]/max+"%";
        tr.cells[1].append(bar);
      }
      remoteRows.push({clock,reader_over_direct:p?.ratio??null,pointwise:p?.pointwise??null,
        paired_n:p?.n??null,...r});
    }
  }
  for(const field of ["delay","policy","clock"]) q("open-"+field).addEventListener("change",showHTTP);
  q("open-export").addEventListener("click",()=>download("reopens",remoteRows));
  showHTTP();

  const chart=q("foot-chart"), slider=q("foot-size");
  const headings={reads:"Additional logical reads",ms:"Elapsed time per batch",cpu_ms:"CPU time per batch"};
  let points=[],metric;
  const countText=p=>p.count+" rows";
  const signed=x=>x==null?"—":(x>0?"+":"")+number(x)+" B";
  const timeRatio=p=>p.n?ratio(p.ratio)+" ("+bounds(p.pointwise)+")":"—";

  function plot() {
    const width=chart.clientWidth;
    if(!width || !points.length) return;
    const reads=metric==="reads";
    const sheet=reads?["logical_delta"]:["one_"+metric,"four_"+metric];
    const range=reads?["logical_min","logical_max"]:sheet;
    const values=points.flatMap(p=>range.map(k=>p[k])).filter(Number.isFinite);
    if(!values.length) {
      chart.replaceChildren(el("p","No eligible values at these settings."));
      return;
    }
    const extent=Math.max(1,...values.map(Math.abs));
    const factor=reads ? (extent>=2**20?2**20:extent>=1024?1024:1) : 1;
    const unit=reads ? (factor===1?"B":factor===1024?"KiB":"MiB") : "ms";
    q("foot-heading").textContent=headings[metric]+" · "+unit;
    const low=Math.min(0,...values)/factor, high=Math.max(0,...values)/factor;
    const step0=(high-low||1)/4, magnitude=10**Math.floor(Math.log10(step0));
    const step=[1,2,2.5,5,10].find(v=>v*magnitude>=step0)*magnitude;
    const min=Math.floor(low/step), max=high===low?min+1:Math.ceil(high/step);
    const height=width<420?242:270, top=15, bottom=height-28;
    const ticks=Array.from({length:max-min+1},(_,i)=>(i+min)*step);
    const left=12+8*Math.max(...ticks.map(v=>number(v).length)), right=width-17;
    const x=p=>left+(p.count-points[0].count)*(right-left)/(points.at(-1).count-points[0].count);
    const y=v=>bottom-(v/factor/step-min)*(bottom-top)/(max-min);
    const svg=shape("svg",{width,height,viewBox:"0 0 "+width+" "+height,role:"img",
      "aria-label":q("foot-heading").textContent+" for batches of 16 to 256 rows. Values are in the table."});
    function text(x,y,label,where) {
      const node=shape("text",{x,y,"text-anchor":where});
      node.textContent=label; svg.append(node);
    }
    for(const v of ticks) {
      const py=y(v*factor);
      svg.append(shape("line",{x1:left,x2:right,y1:py,y2:py,class:v===0?"zero":"grid"}));
      text(left-8,py+4,number(v),"end");
    }
    for (const p of points) if([16,64,128,192,256].includes(p.count) || p.count===190)
      text(x(p),bottom+19,p.count,"middle");
    const selected=Number(slider.value), px=x(points[selected]);
    if(reads) {
      for(let i=1;i<points.length;i++) {
        const a=points[i-1],b=points[i];
        if(!a.n || !b.n) continue;
        const vertices=[[a,a.logical_min],[b,b.logical_min],[b,b.logical_max],[a,a.logical_max]];
        svg.append(shape("polygon",{points:vertices.map(([p,v])=>x(p)+","+y(v)).join(" "),class:"band"}));
      }
    }
    svg.append(shape("line",{x1:px,x2:px,y1:top-4,y2:bottom,class:"cursor"}));
    sheet.forEach((key,j)=>{
      const group=shape("g",{class:j?"parallel":"base"});
      let prev=null;
      for(const [i,p] of points.entries()) {
        const v=p[key];
        if(!Number.isFinite(v)) { prev=null; continue; }
        if(prev) group.append(shape("line",{x1:x(prev),x2:x(p),y1:y(prev[key]),y2:y(v)}));
        const dot=shape("circle",{cx:x(p),cy:y(v),r:i===selected?5.5:2.7});
        const title=shape("title",{});
        title.textContent=countText(p)+" · "+(reads?signed(v):(j?"4 CPUs · ":"1 CPU · ")+ms(v));
        dot.append(title); group.append(dot); prev=p;
      }
      svg.append(group);
    });
    svg.addEventListener("click",event=>{
      const at=event.clientX-svg.getBoundingClientRect().left;
      const nearest=points.reduce((best,p)=>Math.abs(x(p)-at)<Math.abs(x(best)-at)?p:best);
      slider.value=String(points.indexOf(nearest));
      select();
    });
    chart.replaceChildren(svg);
  }

  function select() {
    const i=Number(slider.value), p=points[i];
    q("foot-count").textContent=p.count;
    slider.setAttribute("aria-valuetext",countText(p));
    const title=el("h3",countText(p)+" · 4 vs 1 CPU");
    title.id="foot-point";
    const status=p.n?"Paired differences ranged from "+signed(p.logical_min)+" to "+signed(p.logical_max)+"."
      :"No complete pair at this size.";
    q("foot-readout").replaceChildren(title,el("div",signed(p.logical_delta),"read-value"),
      el("p","Median extra logical bytes. "+status));
    const dd=el("dl");
    for(const [label,k] of [["1 CPU","one_"],["4 CPUs","four_"]]) {
      const v=metric==="reads"?mib(p[k+"logical_read"]):ms(p[k+metric]);
      dd.append(el("dt",label),el("dd",v));
    }
    const reference=p.strip_bytes?" The repeated circle fits in one strip of "+number(p.strip_bytes)+" encoded bytes.":"";
    q("foot-counter").replaceChildren(dd,el("p","Wall time ratio, 4 / 1 CPUs · "+timeRatio(p)+"."+reference));
    Array.from(q("foot-table").tBodies[0].rows).forEach((r,j)=>r.classList.toggle("current",i===j));
    plot();
  }

  function showBatch() {
    const matches=r=>r.pattern===q("foot-pattern").value && r.raster===q("foot-file").value;
    const sample=cells.filter(matches);
    metric=q("foot-measure").value;
    q("foot-heading").textContent=headings[metric];
    q("foot-key").hidden=metric==="reads";
    const last=points.length?slider.value:null;
    const body=table("foot-table",["Rows","1 CPU ms","4 CPU ms","CPU ms on 1","CPU ms on 4",
      "Median extra B","Minimum B","Maximum B","4 / 1 wall (95% interval)"]);
    points=steps.filter(matches).sort((a,b)=>a.count-b.count).map(raw=>{
      const p={...raw};
      for (const row of sample.filter(c=>c.count===p.count)) {
        const prefix=row.cpus===1?"one_":"four_";
        for (const k of ["eligible","counts","ms","cpu_ms","logical_read","physical_read","rss_mib"])
          p[prefix+k]=row[k];
      }
      line(body,p.count,[ms(p.one_ms),ms(p.four_ms),ms(p.one_cpu_ms),ms(p.four_cpu_ms),
        signed(p.logical_delta),signed(p.logical_min),signed(p.logical_max),timeRatio(p)]);
      return p;
    });
    slider.max=String(points.length-1);
    slider.value=last??String(points.findIndex(p=>p.count===190));
    select();
  }
  for(const key of ["pattern","file","measure"]) q("foot-"+key).addEventListener("change",showBatch);
  q("foot-export").addEventListener("click",()=>download("footprint",points));
  slider.addEventListener("input",select);
  new ResizeObserver(plot).observe(chart);
  showBatch();
}
