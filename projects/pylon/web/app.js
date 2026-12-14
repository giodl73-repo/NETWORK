const $=id=>document.getElementById(id);
const defaults={branches_mw:[3100,1000,1000],demand_mw:2500,multiplier_percent:100};
const ids=['branch-0','branch-1','branch-2','demand','multiplier'];
let ready=false,latest=0,result=null,timer;
function valid(v){return v&&Object.keys(v).length===3&&Array.isArray(v.branches_mw)&&v.branches_mw.length===3&&v.branches_mw.every(n=>Number.isFinite(n)&&n>=0&&n<=5000&&n%10===0)&&Number.isFinite(v.demand_mw)&&v.demand_mw>=0&&v.demand_mw<=10000&&v.demand_mw%10===0&&Number.isFinite(v.multiplier_percent)&&v.multiplier_percent>=0&&v.multiplier_percent<=100&&Number.isInteger(v.multiplier_percent);}
function sync(v){v.branches_mw.forEach((n,i)=>$('branch-'+i).value=n);$('demand').value=v.demand_mw;$('multiplier').value=v.multiplier_percent;labels();}
function labels(){for(const id of ids)$(id+'-value').textContent=$(id).value;}
function input(){return {branches_mw:ids.slice(0,3).map(id=>Number($(id).value)),demand_mw:Number($('demand').value),multiplier_percent:Number($('multiplier').value)};}
function status(text,error=false){$('status').textContent=text;$('status').classList.toggle('error',error);}
function notifyLauncher(state) {
 if(window.parent===window || launcherState===state)return;
 launcherState=state;
 window.parent.postMessage({type:'portfolio.workbench.status.v1',project:'PYLON',state},location.origin);
}

function failEngine(message) {
 clearTimeout(startupTimer);
 ready=false;
 worker?.terminate();
 worker=null;
 disable();
 $('retry').hidden=false;
 status(message,true);
 notifyLauncher('error');
}

function disable(){result=null;$('share').disabled=true;$('download').disabled=true;}
function compute(){clearTimeout(timer);labels();disable();latest++;if(ready){status('Computing scenario…');worker.postMessage({type:'evaluate',id:latest,input:input()});}}
let worker,startupTimer,launcherState;
const number=v=>(v===0?0:v).toLocaleString('en-US',{maximumFractionDigits:2});
function render(data,ms) {
 result=data;
 const {baseline,scenario}=data;
 $('total').textContent=number(baseline.incident_rating_mw)+' → '+number(scenario.incident_rating_mw);
 $('remaining').textContent=number(baseline.remaining_after_largest_loss_mw)+' → '+number(scenario.remaining_after_largest_loss_mw);
 $('margin').textContent='After largest loss: '+number(baseline.loss_margin_mw)+' → '+number(scenario.loss_margin_mw)+' MW. Intact: '+number(baseline.intact_margin_mw)+' → '+number(scenario.intact_margin_mw)+' MW.';
 ['a','b','c'].forEach((id,i)=>$(id+'-rating').textContent=id.toUpperCase()+' · '+number(scenario.effective_branches_mw[i])+' MW');
 $('load-label').textContent=number(data.input.demand_mw)+' MW assumed';
 $('share').disabled=false;
 $('download').disabled=false;
 status('Ready · Rust calculation '+ms.toFixed(2)+' ms');
 notifyLauncher('ready');
}

function startEngine() {
 $('retry').hidden=true;
 if(launcherState==='error')status('Loading Rust engine…');
 try {
  const activeWorker=new Worker(new URL('./worker.js',import.meta.url),{type:'module'});
  worker=activeWorker;
  startupTimer=setTimeout(()=>failEngine('The Rust engine could not load in time. Retry the comparison engine.'),15000);
  activeWorker.onmessage=({data})=>{
   if(worker!==activeWorker)return;
   if(data.type==='ready'){
    clearTimeout(startupTimer);
    ready=true;
    compute();
   }else if(data.type==='error'&&data.id===undefined){
    failEngine('The Rust engine could not load: '+data.message);
   }else if(data.id===latest){
    if(data.type==='result')render(data.result,data.ms);
    else status(data.message,true);
   }
  };
  activeWorker.onerror=()=>{
   if(worker===activeWorker)failEngine('The Rust engine could not load. Retry the comparison engine.');
  };
  activeWorker.postMessage({type:'init'});
 }catch(error){
  failEngine('The Rust engine could not load: '+error.message);
 }
}

$('controls').addEventListener('submit',e=>e.preventDefault());
for(const id of ids)$(id).addEventListener('input',()=>{labels();disable();latest++;clearTimeout(timer);timer=setTimeout(compute,80);});
$('controls').addEventListener('reset',()=>setTimeout(()=>{sync(defaults);history.replaceState(null,'',location.pathname);compute();},0));
$('reinforce').onclick=()=>{const value=input();value.branches_mw[1]=Math.min(5000,value.branches_mw[1]+500);sync(value);compute();};
$('share').onclick=async()=>{if(!result)return;const url=new URL(location.href);url.search='';url.hash='';url.searchParams.set('scenario',JSON.stringify(result.input));history.replaceState(null,'',url);try{await navigator.clipboard.writeText(url.href);status('Scenario link copied.');}catch{status('Scenario link is in the address bar.');}};
$('download').onclick=()=>{if(!result)return;const url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)+'\n'],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download='pylon-scenario.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
let initial=defaults;try{const raw=new URLSearchParams(location.search).get('scenario');if(raw){if(raw.length>4096)throw Error();const value=JSON.parse(raw);if(!valid(value))throw Error();initial=value;}}catch{status('Invalid scenario; showing synthetic baseline.');}sync(initial);
$('retry').addEventListener('click',startEngine);
startEngine();
