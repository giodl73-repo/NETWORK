const $=s=>document.querySelector(s);
const inputs=document.querySelectorAll('#west,#east,#daylight,#reset');
let worker,startupTimer,launcherState;
let ready=false,request=0,timer,result,svgUrl;
for(const [i,name]of ['West A','West B','East A','East B'].entries()){const label=document.createElement('label');label.htmlFor=`unit-${i}`;label.textContent=name;const select=document.createElement('select');select.id=label.htmlFor;select.disabled=true;for(const [value,text]of [['0','Zone A'],['1','Zone B']]){const option=new Option(text,value);select.add(option);}select.value=i<2?'0':'1';select.onchange=calculate;$('#assignments').append(label,select);}
function calculate(){request++;clearTimeout(timer);$('#west-value').textContent=$('#west').value;$('#east-value').textContent=$('#east').value;if(!ready)return;result=null;$('#export').disabled=true;$('#status').textContent='Evaluating…';timer=setTimeout(()=>worker.postMessage({id:request,assignment:[0,1,2,3].map(i=>Number($(`#unit-${i}`).value)),west:Number($('#west').value),east:Number($('#east').value),daylight:Number($('#daylight').value)}),80);}
function notifyLauncher(state) {
 if(window.parent===window || launcherState===state)return;
 launcherState=state;
 window.parent.postMessage({type:'portfolio.workbench.status.v1',project:'ZONES',state},location.origin);
}

function fail(message) {
 result=null;
 $('#status').textContent=message;
 $('#export').disabled=true;
 $('#map').hidden=true;
 $('#verdict').textContent='Could not evaluate';
}

function failEngine(message) {
 clearTimeout(startupTimer);
 clearTimeout(timer);
 ready=false;
 worker?.terminate();
 worker=null;
 fail(message);
 setControls(false);
 $('#retry').hidden=false;
 notifyLauncher('error');
}

function setControls(enabled) {
 for(const control of [...inputs,...document.querySelectorAll('#assignments select'),$('#share')])control.disabled=!enabled;
}

function render(data) {
 result=data.result;const r=result.report,f=result.fit;$('#error').textContent=(Number($('#daylight').value)===0?f.current_weighted_mean_standard_error_minutes:f.current_weighted_mean_dst_error_minutes).toFixed(2);$('#edges').textContent=r.boundary_edges;$('#moved').textContent=r.moved_population;$('#verdict').textContent=r.all_zones_connected?'Zones connected':'Disconnected zones';$('#baseline').textContent=`Standard-clock baseline: ${result.baseline.weighted_mean_absolute_error_minutes.toFixed(2)} minutes mean error. Standard-clock experiment: ${r.weighted_mean_absolute_error_minutes.toFixed(2)} minutes.`;$('#status').textContent=`4 synthetic units · ${data.ms.toFixed(1)} ms · processing stays on your device`;if(svgUrl)URL.revokeObjectURL(svgUrl);svgUrl=URL.createObjectURL(new Blob([result.svg],{type:'image/svg+xml'}));$('#map').src=svgUrl;$('#map').hidden=false;$('#scores').replaceChildren();for(const unit of f.unit_scores){const row=document.createElement('tr');for(const value of [unit.unit_name,unit.population,unit.current_standard_error_minutes.toFixed(1),unit.current_dst_error_minutes.toFixed(1)]){const cell=document.createElement('td');cell.textContent=value;row.append(cell);}$('#scores').append(row);}$('#export').disabled=false;
 notifyLauncher('ready');
}

function startEngine() {
 $('#retry').hidden=true;
 $('#status').textContent='Loading Rust evaluator…';
 try {
  const activeWorker=new Worker('./worker.js',{type:'module'});
  worker=activeWorker;
  startupTimer=setTimeout(()=>failEngine('Evaluator could not load in time. Retry the evaluator.'),15000);
  activeWorker.onerror=()=>{
   if(worker===activeWorker)failEngine('Evaluator could not load. Retry the evaluator.');
  };
  activeWorker.onmessage=({data})=>{
   if(worker!==activeWorker)return;
   if(data.type==='ready'){
    clearTimeout(startupTimer);
    ready=true;
    setControls(true);
    calculate();
    return;
   }
   if(data.type==='error'&&data.id===undefined){
    failEngine('Evaluator could not load: '+data.message);
    return;
   }
   if(data.id!==request)return;
   if(data.type==='error')fail(data.message);
   else if(data.type==='result')render(data);
  };
  activeWorker.postMessage({type:'init'});
 }catch(error){
  failEngine('Evaluator could not load: '+error.message);
 }
}

for(const id of ['west','east'])$(`#${id}`).oninput=calculate;$('#daylight').onchange=calculate;
$('#reset').onclick=()=>{$('#west').value='-360';$('#east').value='-300';$('#daylight').value='0';for(let i=0;i<4;i++)$(`#unit-${i}`).value=i<2?'0':'1';history.replaceState(null,'',location.pathname);calculate();};
$('#share').onclick=async()=>{const url=new URL(location.href);url.search='';for(const id of ['west','east','daylight'])url.searchParams.set(id,$(`#${id}`).value);url.searchParams.set('units',[0,1,2,3].map(i=>$(`#unit-${i}`).value).join(''));history.replaceState(null,'',url);try{await navigator.clipboard.writeText(url.href);}catch{}$('#status').textContent='Experiment link is in the address bar.';};
$('#export').onclick=()=>{if(!result)return;const url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)],{type:'application/json'}));const link=document.createElement('a');link.href=url;link.download='zones-synthetic-comparison.json';link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
const params=new URLSearchParams(location.search);for(const id of ['west','east']){const n=Number(params.get(id));if(params.has(id)&&Number.isInteger(n)&&n>=-720&&n<=840&&n%15===0)$(`#${id}`).value=n;}if(['0','60'].includes(params.get('daylight')))$('#daylight').value=params.get('daylight');if(/^[01]{4}$/.test(params.get('units')||''))for(let i=0;i<4;i++)$(`#unit-${i}`).value=params.get('units')[i];$('#retry').onclick=startEngine;startEngine();
