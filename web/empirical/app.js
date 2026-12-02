"use strict";
const $=id=>document.getElementById(id);
const presets={h0:"67.4",m:"0.315",r:"0.000092",k:"0",z:"3"};
const labels={redshift:"Redshift",scale_factor:"Scale factor",hubble_km_s_mpc:"Hubble parameter (km/s/Mpc)",age_gyr:"Cosmic age (Gyr)",lookback_gyr:"Lookback time (Gyr)",radial_mpc:"Radial distance (Mpc)",transverse_mpc:"Transverse distance (Mpc)",angular_mpc:"Angular distance (Mpc)",luminosity_mpc:"Luminosity distance (Mpc)",omega_m_z:"Matter contribution",omega_r_z:"Radiation contribution",omega_k_z:"Curvature contribution",omega_lambda_z:"Λ contribution",D_normalized_today:"Normalized growth D",f_dlnD_dlna:"Growth rate f"};
let data=null, generation=0, controller=null;
function clear(message){
  data=null;$("metric").replaceChildren();$("metric").disabled=true;$("plot").replaceChildren();$("values").replaceChildren();$("plot-caption").textContent="No current result.";$("export-result").disabled=true;$("export-manifest").disabled=true;$("status").textContent=message;
}
function invalidate(){generation++;if(controller)controller.abort();$("run").disabled=false;clear("Inputs changed. Run the reference.");}
function mode(){
  const g=$("model").value==="linear-growth", f=$("model").value==="flat-flrw";
  for(const [id,hidden] of [["h0",g],["r",g],["k",f]]){
    $(id).disabled=hidden;$(id==="h0"?"h-label":id+"-label").hidden=hidden;
  }
  $("z").max=g?"20":"10000";
  $("domain").textContent=g?"Radiation-free growth only; z ≤ 20.":"Expanding background; z ≤ 10,000. Native solver rejects unsupported density combinations.";
}
function svg(tag,attrs,text){
  const el=document.createElementNS("http://www.w3.org/2000/svg",tag);
  for(const [k,v] of Object.entries(attrs))el.setAttribute(k,String(v));
  if(text!==undefined)el.textContent=text;return el;
}
function fmt(n){return n===0?"0":Math.abs(n)<.001||Math.abs(n)>=1e6?n.toExponential(5):n.toLocaleString("en-US",{maximumSignificantDigits:7});}
function draw(){
  if(!data)return;
  const metric=$("metric").value, rows=data.samples, end=rows.at(-1);
  const ys=rows.map(r=>r[metric]);let lo=Math.min(...ys),hi=Math.max(...ys);
  if(lo===hi){lo-=Math.max(1,Math.abs(lo)*.1);hi+=Math.max(1,Math.abs(hi)*.1);}
  const x=r=>62+552*(end.redshift===0?0:r.redshift/end.redshift);
  const y=v=>248-210*(v-lo)/(hi-lo);
  const plot=$("plot");plot.replaceChildren();
  for(let i=0;i<=4;i++){
    const yy=248-i*210/4;
    plot.append(svg("line",{x1:62,x2:614,y1:yy,y2:yy,stroke:"#294350"}),svg("text",{x:56,y:yy+4,"text-anchor":"end",fill:"#a5bbc3","font-size":11},fmt(lo+(hi-lo)*i/4)));
  }
  plot.append(svg("polyline",{points:rows.map(r=>x(r)+","+y(r[metric])).join(" "),fill:"none",stroke:"#e5c489","stroke-width":2.5}));
  for(const r of rows)plot.append(svg("circle",{cx:x(r),cy:y(r[metric]),r:3,fill:"#e5c489"}));
  plot.append(svg("text",{x:62,y:272,fill:"#a5bbc3","font-size":12},"z = 0"),svg("text",{x:614,y:272,"text-anchor":"end",fill:"#a5bbc3","font-size":12},"z = "+fmt(end.redshift)));
  $("plot-caption").textContent=labels[metric]+" · 17 native samples · linear redshift grid";
  $("values").replaceChildren();
  for(const [key,value] of Object.entries(end)){
    const dt=document.createElement("dt"),dd=document.createElement("dd");
    dt.textContent=labels[key]||key;dd.textContent=fmt(value);$("values").append(dt,dd);
  }
}
function save(obj,name){const url=URL.createObjectURL(new Blob([JSON.stringify(obj,null,2)+"\n"],{type:"application/json"}));const a=document.createElement("a");a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);}
$("model").addEventListener("change",()=>{mode();invalidate();});
for(const id of Object.keys(presets))$(id).addEventListener("input",invalidate);
$("reset").addEventListener("click",()=>{$("model").value="flat-flrw";for(const [id,v] of Object.entries(presets))$(id).value=v;mode();invalidate();});
$("metric").addEventListener("change",draw);
$("export-result").addEventListener("click",()=>{if(data)save(data,"empirical-result.json");});
$("export-manifest").addEventListener("click",()=>{if(data)save({schema:"phimatrix.empirical-experiment/1",id:"workbench-endpoint",classification:"MODERN_REFERENCE",datasets:[],cases:[{id:"endpoint",model:data.model,parameters:data.parameters,expect:"SUCCESS"}]},"empirical-manifest.json");});
$("experiment").addEventListener("submit",async event=>{
  event.preventDefault();if(controller)controller.abort();controller=new AbortController();const signal=controller.signal,token=++generation;clear("Calculating native reference…");$("run").disabled=true;
  const q=new URLSearchParams({model:$("model").value});
  for(const id of Object.keys(presets))if(!$(id).disabled)q.set(id,$(id).value);
  try{
    const res=await fetch("/api/empirical?"+q,{signal});if(!res.ok)throw Error(await res.text());
    const obj=await res.json();if(token!==generation)return;
    if(obj.schema!=="phimatrix.empirical-workbench/1"||obj.classification!=="MODERN_REFERENCE"||obj.samples.length!==17)throw Error("Unexpected native result");
    data=obj;
    for(const key of Object.keys(obj.samples[0]).filter(k=>k!=="redshift")){const option=document.createElement("option");option.value=key;option.textContent=labels[key]||key;$("metric").append(option);}
    $("metric").value=obj.default_metric;$("metric").disabled=false;draw();$("export-result").disabled=false;$("export-manifest").disabled=false;$("status").textContent="Native reference complete.";
  }catch(e){if(token===generation)clear("Reference unavailable: "+e.message);}
  finally{if(token===generation)$("run").disabled=false;}
});
mode();