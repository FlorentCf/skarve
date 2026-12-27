"use strict";

// All totals, order statistics and crossings come from session_review.py.
// This view selects observations. It never extrapolates or fits a curve.
function setupSessionView({data,q,el,shape,labels,engineName,number,ms,ratio,bounds,download,setLink,source,root}) {
  const groups = data.sessions;
  if (!groups.length) return () => {};
  q("session-tab").hidden=false;
  const fileNames = {
    sessions:"Original GeoTIFF",
    "repeat-tiles":"Original + paid conversions",
    "repeat-owned":"Existing tiled COG"
  };
  const names = {
    "best-per-round":"Best direct rival per round",
    "best-paid-per-round":"Best rival incl. builds per round"
  };
  const name = key => names[key] || labels[key] ||
    (key.endsWith("-cog") ? engineName(key.slice(0,-4))+" + COG build" : engineName(key));
  const controls = ["file","case","cpu","target","rival"].map(k=>q("session-"+k));
  const [file,work,cpu,plan,other] = controls;
  const slider = q("session-calls"), chart = q("session-chart");
  const by = (arr,key) => Array.from(new Set(arr.map(b=>String(b[key]))));
  const choose = (select,keys,label,fallback) => {
    const current=select.value;
    select.replaceChildren(...keys.map(k=>new Option(label(k),k)));
    select.value=keys.includes(current)?current:keys.includes(fallback)?fallback:keys[0];
    select.disabled=keys.length===1;
  };
  const count = n => number(n)+" call"+(n===1?"":"s");
  let batch,curve,left,right,position,mode="ratio",margins;

  function records() {
    return curve.ratio.map((v,i)=>({
      series:batch.series,case:batch.case,cpus:batch.cpus,target:plan.value,rival:other.value,
      calls:i+1,horizon:batch.horizon,target_ms:left[i],rival_ms:right[i],n:batch.n,
      cheaper:curve.cheaper[i],ratio:v,pointwise:[curve.lo[i],curve.hi[i]],
      first:curve.first,sustained:curve.sustained,best_direct:batch.best_direct
    }));
  }

  function table() {
    const t=q("session-table"), head=el("thead"), row=el("tr"), body=el("tbody");
    for (const title of ["Calls",name(plan.value),name(other.value),"Ratio","Pointwise interval","Prepared faster"]) {
      const col=el("th",title);
      col.scope="col"; row.append(col);
    }
    head.append(row);
    for(const r of records()) {
      const tr=el("tr"), key=el("th",r.calls);
      key.scope="row"; tr.append(key);
      for(const field of [ms(r.target_ms),ms(r.rival_ms),ratio(r.ratio),bounds(r.pointwise),r.cheaper+" / "+r.n]) {
        tr.append(el("td",field));
      }
      body.append(tr);
    }
    t.replaceChildren(head,body);
  }

  function selected() {
    const i=position-1, r=curve.ratio[i];
    q("session-count").textContent=position+" / "+batch.horizon;
    slider.value=String(position);
    slider.setAttribute("aria-valuetext",count(position)+" of "+batch.horizon);
    const title=el("h3","After "+count(position)); title.id="session-point";
    const times=el("dl");
    for(const [k,v] of [[plan.value,left[i]],[other.value,right[i]]]) {
      times.append(el("dt",name(k)),el("dd",ms(v)));
    }
    const metric=el("div",ratio(r),"session-value");
    const note=el("p","Paired ratio · "+bounds([curve.lo[i],curve.hi[i]])+" pointwise interval");
    const wins=el("p",name(plan.value)+" was faster in "+curve.cheaper[i]+" of "+batch.n+" sessions.");
    q("session-details").replaceChildren(title,times,metric,note,wins);
  }

  function describe() {
    const fileNote = {
      sessions:"Both paths start from the original Djibouti population file.",
      "repeat-tiles":"Each conversion to a tiled cloud-optimized GeoTIFF (COG) is charged to that path.",
      "repeat-owned":"Every reader starts from the same existing COG. Further preparation is charged."
    };
    const repeated = {
      drive:"Each call covers all 12 road catchments.",
      retail:"Each call covers 256 locations.",
      visit:"Each call covers one location in the ordered 25-stop sequence, repeated from the start."
    };
    q("session-method").textContent=fileNote[batch.series]+" "+
      (repeated[work.value]||"Each call repeats the same zone.")+" Only complete, validated sessions are available here.";
    const comparison = names[other.value] ?
      "The comparison uses hindsight to choose the lowest total outside Skarve in each round through each call count"+
      (other.value==="best-per-round"?" among readers without preparation.":" including preparation and excluding the selected path.")+
      " It never switches readers within that total. " : "";
    q("session-note").textContent=comparison+
      "A crossover uses the median paired ratio. Separate time medians can cross elsewhere. "+
      "Pointwise intervals have at least 95% nominal coverage for a fixed comparison. "+
      "These exploratory checks carry no family-wide verdict.";
    const since = curve.sustained;
    const crossing=el("h3",since==null ? (curve.first==null?"No crossover":"Lead reversed") :
        since===batch.horizon?"Ahead on the last call":"Ahead from call "+since);
    const explanation=curve.first==null ? "The paired median never favored "+name(plan.value)+" in "+count(batch.horizon)+"." :
      since===curve.first && since<batch.horizon ?
      name(plan.value)+" took the lead and kept it through call "+batch.horizon+"." :
      "The paired median first favored "+name(plan.value)+" at call "+curve.first+
      (since==null ? ". Its lead did not last." : since===batch.horizon ?
       ". No later calls were measured." :
       ". After at least one reversal, its lead lasted through call "+batch.horizon+".");
    q("session-crossing").replaceChildren(crossing,el("p",explanation));
    setLink(q("session-source"),source(data.series[batch.series]));
    setLink(q("session-methods"),root+"tables/"+(data.recheck?"RECHECK_":"")+"SESSIONS.md");
    table();
  }

  function draw() {
    if (!batch || q("sessions").hidden) return;
    const W=chart.clientWidth, H=W<480?232:280;
    if(!W) return;
    const logarithmic=mode==="ratio", n=batch.horizon, i=position-1;
    q("session-chart-title").textContent=logarithmic?"Rival time ÷ prepared time":"Cumulative time";
    q("session-ratios").setAttribute("aria-pressed",String(logarithmic));
    q("session-times").setAttribute("aria-pressed",String(!logarithmic));
    const key=q("session-key");
    if (logarithmic) {
      key.replaceChildren(el("span","Above 1× favors "+name(plan.value),"solid-key"),
                          el("span","Pointwise interval","band-key"),el("span","Log scale"));
    } else {
      key.replaceChildren(el("span",name(plan.value),"solid-key"),el("span",name(other.value),"dash-key"));
    }
    const plot=shape("svg",{viewBox:"0 0 "+W+" "+H,role:"img",width:W,height:H,
      "aria-label":(logarithmic?"Median paired ratios on a log scale":"Median total milliseconds")+
       " through "+count(n)+". Select the call count below or use the table for exact values."});
    const add=(tag,attrs,content)=>{
      const s=shape(tag,attrs);
      if(content!=null) s.textContent=content;
      plot.append(s); return s;
    };
    const ticks=[], start=logarithmic?54:63, end=W-18, top=17, bottom=H-32;
    const x=j=>start+(end-start)*j/(n-1);
    margins={start,end};
    let y;
    if (logarithmic) {
      const a=Math.min(-.2,...curve.lo.map(Math.log2)), b=Math.max(.2,...curve.hi.map(Math.log2));
      const step=Math.max(.25,2**Math.ceil(Math.log2((b-a)/5)));
      const low=Math.floor(a/step)*step, high=Math.ceil(b/step)*step;
      y=v=>bottom-(Math.log2(v)-low)/(high-low)*(bottom-top);
      for(let v=low;v<=high;v+=step) {
        const val=2**v;
        ticks.push([val,(val<.01?val.toExponential(1):Number(val.toPrecision(3)))+"×"]);
      }
    } else {
      const max=Math.max(...left,...right), fraction=max/4;
      const unit=10**Math.floor(Math.log10(fraction));
      const step=[1,2,2.5,5,10].find(v=>v*unit>=fraction)*unit;
      const high=Math.ceil(max/step)*step;
      y=v=>bottom-v/high*(bottom-top);
      for(let k=0;k*step<=high;k++) {
        const val=k*step;
        ticks.push([val,high>=2000?number(val/1000)+" s":number(val)+" ms"]);
      }
    }
    const points=seq=>seq.map((v,j)=>x(j)+","+y(v));
    const line=(x1,y1,x2,y2,cls)=>add("line",{x1,y1,x2,y2,class:cls});
    for(const [t,label] of ticks) {
      line(start,y(t),end,y(t),"grid");
      add("text",{x:start-9,y:y(t)+4,"text-anchor":"end"},label);
    }
    const slots=W<430?3:6;
    const stride=[2,3,4,5,6,8,10,12,15,16,20,25,30,32,40,50,64].find(s=>s*slots>=n && n%s===0)||n;
    for(let k=0;k<=n;k+=stride) {
      const call=Math.max(1,k);
      add("text",{x:x(call-1),y:H-11,"text-anchor":"middle"},call);
    }
    if(logarithmic) {
      add("polygon",{points:[...points(curve.lo),...points(curve.hi).reverse()].join(" "),class:"band"});
      line(start,y(1),end,y(1),"parity");
    }
    line(x(i),top,x(i),bottom,"cursor");
    for(const [values,cls] of logarithmic?[[curve.ratio,"solid"]]:[[right,"dash"],[left,"solid"]]) {
      add("polyline",{points:points(values).join(" "),class:cls});
      add("circle",{cx:x(i),cy:y(values[i]),r:5,class:cls});
    }
    chart.replaceChildren(plot);
  }

  function update() {
    const last=position===batch?.horizon;
    choose(file,by(groups,"series"),k=>fileNames[k],"sessions");
    const study=groups.filter(b=>b.series===file.value);
    choose(work,by(study,"case"),k=>k==="visit"?"25 stops in sequence":data.short[k],"three");
    const cases=study.filter(b=>b.case===work.value);
    choose(cpu,by(cases,"cpus"),k=>k,"4");
    batch=cases.find(b=>b.cpus===Number(cpu.value));
    choose(plan,Object.keys(batch.plans),name,"skarve-skv");
    const peers=batch.plans[plan.value];
    const priority=["skarve","best-per-round","best-paid-per-round",batch.best_direct];
    const ordered=Array.from(new Set([...priority,...Object.keys(peers)])).filter(k=>peers[k]);
    choose(other,ordered,name,"skarve");
    curve=peers[other.value];
    left=batch.totals[plan.value]; right=batch.totals[curve.total];
    slider.max=String(batch.horizon);
    position=last||!position?batch.horizon:Math.min(position,batch.horizon);
    describe(); selected(); draw();
  }

  controls.forEach(c=>c.addEventListener("change",update));
  slider.addEventListener("input",()=>{position=Number(slider.value); selected(); draw();});
  chart.addEventListener("click",event=>{
    if(!margins) return;
    const {start,end}=margins;
    const f=(event.clientX-chart.getBoundingClientRect().left-start)/(end-start);
    position=1+Math.round(Math.max(0,Math.min(1,f))*(batch.horizon-1));
    selected(); draw();
  });
  q("session-ratios").addEventListener("click",()=>{mode="ratio"; draw();});
  q("session-times").addEventListener("click",()=>{mode="time"; draw();});
  q("session-export").addEventListener("click",()=>download("sessions",records()));
  new ResizeObserver(draw).observe(chart);
  return ()=>batch?draw():update();
}
