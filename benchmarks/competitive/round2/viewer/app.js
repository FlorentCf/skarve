"use strict";
const $=id=>document.getElementById(id);
const db=JSON.parse($("data").textContent);
const rows=db.rows.map((v,i)=>Object.assign({id:i},Object.fromEntries(db.columns.map((k,j)=>[k,v[j]]))));
const names={"skarve":"Direct","skarve-skv":"SKV",direct:"Direct",auto:"SKV",plan:"Plan","plan-skv":"Plan on SKV",
  "plan-disk":"Disk + ID check","native-disk":"Native disk","geohalo-ram":"GeoHalo RAM","extractrs-ram":"extractrs RAM",
  "terrio-reducer":"Terrio.ZonalReducer","rc-direct":"3071aa4 Direct","rc-skv":"3071aa4 SKV",
  "gdal-feature":"GDAL feature","gdal-raster":"GDAL raster","controlledburn-033":"controlledburn 0.3.3",
  "prior-direct":"d4207ab Direct","prior-auto":"d4207ab SKV","prior-plan":"d4207ab plan","prior-plan-skv":"d4207ab plan on SKV",
  previous:"Earlier build",internal:"Same build",external:"External",total:"Total",query:"Query","all-in":"With conversion",
  build:"Build only",increment:"Increment",reuse:"Reuse",registered:"Registered",fixed:"Fixed",primary:"Single call",converted:"SKV conversion",
  arrivals:"Arrivals",bundle:"Bundle",win:"Win",loss:"Loss",inconclusive:"Uncertain",equivalent:"Equivalent",excluded:"Excluded"};
const desc={
  registered:["Direct and existing SKV","Nine workloads on two CPU budgets. Each target has eight registered rivals. The 18 internal SKV versus Direct controls are available under Comparator. Only simultaneous limits support claims."],
  specialist:["Four calls including setup","TIFF plan against three RAM specialists. Reopen one raster four times or process four arriving layers. Each full clock includes initial construction and cleanup. Limits cover this 54-slot family."],
  admin:["Rwanda admin diagnostic","Same worker for 23155a0 and d4207ab. Compare 13 single requests or 21 four-call trajectories. Use Comparator to isolate earlier builds. Individual limits here are descriptive."],
  pointwise:["Other clocks","First-request SKV conversion, earlier calls, reuse, individual increments, disk-backed paths, simultaneous bundles and other pairings. A single set of rounds supports several prices. Individual limits are descriptive."],
  losses:["Every median below 20/21","Includes uncertain signals, internal controls, prior versions and repeated prices of the same trials. The selected registered stage and four-call specialist family use simultaneous limits. Other directions are descriptive."]
};
const lookup=x=>names[x]||String(x??"—");
const esc=x=>String(x??"—").replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;").replaceAll('"',"&quot;");
const fmt=(x,n=4)=>x==null?"—":x.toFixed(n);
const formal=r=>r.scope==="registered"||r.scope==="specialist";
const panel=r=>r.scope==="registered"?"Registered":r.scope==="admin"?"Admin · "+lookup(r.panel):lookup(r.panel)+(formal(r)?" · four calls":" · extra");
const ident=r=>r.case+" · "+r.cpus+"c";
const metric=r=>lookup(r.clock)+(r.horizon?" · "+r.horizon+(r.horizon===1?" call":" calls"):"");
const el=(tag,html,attr="")=>"<"+tag+(attr?" "+attr:"")+">"+html+"</"+tag+">";
const attr=x=>'class="'+esc(x)+'"';
const textCells=(v,tag="td")=>v.map(t=>el(tag,esc(t))).join("");
const grid=(titles,content)=>el("table",el("thead",el("tr",textCells(titles,"th")))+el("tbody",content.join("")),'class="expense"');
const pill=r=>el("span",esc(lookup(r.outcome)),attr("pill "+r.outcome));
const position=x=>Math.max(0,Math.min(100,50+50*Math.log2(x)));
const pageSize=14;
let active="",page=0,base=[],view=[];
const keys={work:"case",cpu:"cpus",target:"target",kind:"kind",rival:"rival",basis:"clock",horizon:"horizon",decision:"outcome"};
const rowName=(k,x)=>k==="horizon"?(x==="0"?"Phase only":x):k==="work"?x:
  ["target","rival"].includes(k)&&["losses","pointwise"].includes(active)&&["skarve","skarve-skv","auto","direct"].includes(x)?
    lookup(x)+(x.startsWith("skarve")?" · registered":" · other"):lookup(x);
function init(){
  const s=db.registered;
  const cards=[
    [s.registered.win+" / "+s.registered.eligible,"Registered external wins"],
    [s.specialist.win+" / "+s.specialist.eligible,"Setup-paid specialist wins"],
    [db.state.step_errors+" / "+db.state.step_rows.toLocaleString("en-US"),"Incorrect stepped-ring rows"],
    [db.state.node_keys+" / "+db.state.file_keys,"Unique keys after Node load"]
  ];
  $("summary").innerHTML=cards.map(([n,t])=>el("div",el("strong",n)+el("span",t))).join("");
  for(const id of Object.keys(keys))$(id).onchange=filter;
  $("order").onchange=filter;
  $("filters").onclick=()=>{
    const opened=$("choices").classList.toggle("show");
    $("filters").textContent=opened?"Hide filters":"Show filters";
    $("filters").setAttribute("aria-expanded",opened);
  };
  for(const button of document.querySelectorAll("nav button"))button.onclick=()=>activate(button.dataset.tab);
  $("focus").onclick=()=>{
    $("work").value="admin";
    $("cpu").value="1";
    for(const id of ["rival","target","basis","decision","horizon"])if(!$(id).disabled)$(id).value="";
    $("kind").value="external"; filter();
  };
  $("back").onclick=()=>{page--;draw();};
  $("next").onclick=()=>{page++;draw();};
  $("clear").onclick=()=>activate(active);
  $("csv").onclick=download;
  for(const k of db.ks)$("ulp").add(new Option(String(k),String(k)));
  $("ulp").value="5";
  for(const id of ["axis","role","ulp"])$(id).onchange=renderStep;
  renderStep();
  const ids=db.ids;
  $("idTable").innerHTML=grid(["Stored integer","Node text","Pixel sum"],ids.disk_keys.map((key,i)=>{
    const bad=ids.collisions.flat().includes(i);
    return el("tr",el("td",esc(key))+el("td",esc(ids.node_keys[i]),bad?'class="bad"':"")+el("td",db.sums[i]));
  }));
  activate("registered");
}
function renderStep(){
  const reading=db.steps[[$("axis").value,$("role").value,$("ulp").value].join("-")];
  const titles=["Expected","Flat","Near step","Far step"];
  $("stepTable").innerHTML=grid(["Edge",...db.fields],reading.map((values,i)=>
    el("tr",el("td",titles[i])+values.map((v,j)=>el("td",esc(v===null?"null":v),v!==reading[0][j]?'class="bad"':"")).join(""))));
  $("stepNote").textContent=reading[3].some((v,i)=>v!==reading[0][i])?
    "The far step changed the reported result. Highlighted values differ from the analytic answer.":
    "All three edges match the expected answer at this width and orientation.";
}
function activate(tab){
  active=tab;
  for(const button of document.querySelectorAll("nav button"))button.setAttribute("aria-pressed",button.dataset.tab===tab);
  $("timing").hidden=tab==="gates"; $("gates").hidden=tab!=="gates";
  if(tab==="gates")return;
  [$("title").textContent,$("method").textContent]=desc[tab];
  base=rows.filter(r=>tab==="losses"?r.loss_over_5:r.scope===tab||(tab==="pointwise"&&r.scope==="conversion"));
  for(const [id,key] of Object.entries(keys)){
    const vals=[...new Set(base.map(r=>r[key]).filter(x=>x!=null).map(String))];
    if(id==="work")vals.sort((a,b)=>db.order.indexOf(a)-db.order.indexOf(b));
    else vals.sort((a,b)=>rowName(id,a).localeCompare(rowName(id,b)));
    $(id).replaceChildren(new Option("All",""));
    for(const v of vals)$(id).add(new Option(rowName(id,v),v));
    $(id).parentElement.hidden=vals.length===1;
    if(vals.length===1){$(id).value=vals[0];$(id).disabled=true;} else $(id).disabled=false;
  }
  if(tab==="registered")$("kind").value="external";
  $("order").value="low";
  filter();
}
function filter(){
  const filters=Object.entries(keys).map(([id,k])=>[k,$(id).value]).filter(([,v])=>v!=="");
  view=base.filter(r=>filters.every(([k,v])=>String(r[k])===v));
  const order=$("order").value;
  view.sort((a,b)=>{
    if(order==="case")return db.order.indexOf(a.case)-db.order.indexOf(b.case)||a.cpus-b.cpus||a.id-b.id;
    if(!a.n||!b.n)return Number(!a.n)-Number(!b.n);
    return (a.ratio-b.ratio)*(order==="high"?-1:1);
  });
  const slow=view.filter(r=>r.loss_over_5).length;
  const excluded=view.filter(r=>!r.n).length;
  $("filters").textContent=($("choices").classList.contains("show")?"Hide":"Show")+" filters · "+filters.filter(([k,v])=>!$(Object.keys(keys).find(i=>keys[i]===k)).disabled).length+" active";
  $("count").textContent=view.length+" comparisons · "+slow+" over 5% slower · "+excluded+" excluded";
  $("csv").disabled=!view.length; page=0; draw();
}
function interval(r){
  if(!r.n)return "—";
  const l=position(r.low),h=position(r.high),v=position(r.ratio);
  return el("span",'<i class="line" style="left:'+l+'%;width:'+(h-l)+'%"></i><i class="dot" style="left:'+v+'%"></i>',
    attr("track "+r.outcome)+' aria-hidden="true"');
}
function draw(){
  const start=page*pageSize,end=Math.min(start+pageSize,view.length);
  const items=view.slice(start,end);
  $("results").innerHTML=items.map(r=>el("tr",
    el("td",el("strong",esc(ident(r)))+el("small",esc(panel(r))))+
    el("td",el("strong",esc(lookup(r.target)))+" / "+esc(lookup(r.rival))+el("small",esc(metric(r))))+
    el("td",interval(r))+el("td",el("strong",fmt(r.ratio)))+el("td",pill(r)),
    'tabindex="0" data-id="'+r.id+'" aria-label="'+esc([ident(r),lookup(r.target),lookup(r.rival),metric(r),fmt(r.ratio),r.outcome].join(", "))+'"')).join("");
  $("range").textContent=view.length?(start+1)+"–"+end+" of "+view.length:"No matches";
  $("back").disabled=!page;$("next").disabled=end>=view.length;
  for(const row of $("results").children){
    const show=()=>{
      select(rows[Number(row.dataset.id)]);
      if(window.innerWidth<=1120)$("detail").scrollIntoView({block:"start"});
    };
    row.onclick=show; row.onkeydown=e=>{if(e.key==="Enter"||e.key===" "){e.preventDefault();show();}};
  }
  if(!items.length)$("results").innerHTML='<tr><td colspan="5">No comparisons match these filters. Reset to see the full panel.</td></tr>';
  select(items[0]);
}
function stat(label,value){
  return el("div",el("dt",esc(label))+el("dd",esc(value)));
}
function select(r){
  for(const row of $("results").children)row.classList.toggle("active",r&&Number(row.dataset.id)===r.id);
  if(!r){$("detail").textContent="Choose a different filter.";return;}
  let html=el("div",esc(panel(r)),attr("eyebrow"))+el("h3",esc(ident(r)))+
    el("p",esc(lookup(r.target)+" vs "+lookup(r.rival)+" · "+metric(r)));
  if(!r.n){
    html+=el("p",r.rival==="terra"?"Different definition. This reader uses ellipsoidal area.":
          r.rival==="cogzilla"?"The request spans 1,060 source blocks, beyond the reader limit of 512.":"No complete eligible pair.");
  }else{
    html+=el("div",el("span",fmt(r.ratio,5)+"×",attr("big "+r.outcome))+pill(r),attr("topline"));
    const which=formal(r)?"Simultaneous":"Pointwise";
    let items=stat(which+" limits",fmt(r.low,5)+"–"+fmt(r.high,5))+
      stat("Skarve ms",fmt(r.target_ms,6))+stat("Rival ms",fmt(r.rival_ms,6))+
      stat("Matched rounds",r.n)+stat("Over 5% slower",r.loss_over_5?"Yes":"No");
    if(r.stage)items+=stat("Selected stage",r.stage);
    if(r.previous_verdict)items+=stat("d4207ab result",lookup(r.previous_verdict)+" · "+fmt(r.previous_ratio,5));
    html+=el("dl",items);
    if(!formal(r))html+=el("p","Pointwise direction only. This observation does not enter a formal win count.");
    if(r.target==="skarve-skv"&&["conversion","registered"].includes(r.scope)){
      const quote=db.bills[[r.case,r.cpus,r.rival].join("/")];
      if(quote)html+=el("h4","One conversion · 21-round stage")+el("dl",
        stat("Build ms",fmt(quote[1],5))+stat("SKV query ms",fmt(quote[0],5))+
        stat("Paid ratio",fmt(quote[2],5))+stat("First cheaper, model",quote[3])+stat("First cheaper, seen",quote[4])+
        stat("Stays cheaper through 21 from",quote[5]))+
        el("p","A descriptive price check using one median build fee. A dash means no crossing.");
    }
    if(["fixed","arrivals"].includes(r.panel)&&["total","all-in","query"].includes(r.clock)){
      const trajectory=rows.filter(t=>t.run===r.run&&t.panel===r.panel&&t.case===r.case&&t.cpus===r.cpus&&
        t.target===r.target&&t.rival===r.rival&&t.clock===r.clock).sort((a,b)=>a.horizon-b.horizon);
      if(trajectory.length===4)html+=el("h4","Cumulative paired results")+grid(["Call","Path ms","Rival ms","Ratio"],
        trajectory.map(t=>el("tr",textCells([t.horizon,fmt(t.target_ms,3),fmt(t.rival_ms,3),fmt(t.ratio,4)]))));
    }
    const cells=[r.target,r.rival].map(k=>db.prices[[r.run,r.panel,r.case,r.cpus,k].join("/")]);
    if(cells.every(Boolean)){
      const labels=["Build ms","Save ms","Check ms","Load ms","Later ms","Plan bytes","File bytes","Convert ms"];
      const bills=[];
      for(let i=0;i<db.cost_names.length;i++){
        const pair=cells.map(c=>c[i]);
        if(pair.some(Boolean))bills.push(el("tr",textCells([labels[i],...pair.map(t=>t==null||t===0?"—":fmt(t,i===5||i===6?0:4))])));
      }
      if(bills.length)html+=el("h4","Recorded phases")+grid(["Phase","Path","Rival"],bills)+
        el("p","Query excludes conversion. With conversion charges one median build. Individual phase medians need not add.");
    }
  }
  $("detail").innerHTML=html+'<a href="https://github.com/FlorentCf/skarve/actions/runs/'+r.run+'">Source run '+r.run+' ↗</a>';
}
function download(){
  const cell=x=>'"'+String(x??"").replaceAll('"','""')+'"';
  const lines=[db.columns,...view.map(r=>db.columns.map(c=>r[c]))].map(row=>row.map(cell).join(","));
  const a=document.createElement("a");
  a.href=URL.createObjectURL(new Blob([lines.join("\r\n")+"\r\n"],{type:"text/csv;charset=utf-8"}));
  a.download="23155a0-"+active+".csv";a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),1000);
}
init();
