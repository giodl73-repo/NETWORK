const $=id=>document.getElementById(id);
const defaults={branches_mw:[3100,1000,1000],demand_mw:2500,multiplier_percent:100};
const ids=['branch-0','branch-1','branch-2','demand','multiplier'];
let ready=false,latest=0,result=null,timer;
function valid(v){return v&&Object.keys(v).length===3&&Array.isArray(v.branches_mw)&&v.branches_mw.length===3&&v.branches_mw.every(n=>Number.isFinite(n)&&n>=0&&n<=5000&&n%10===0)&&Number.isFinite(v.demand_mw)&&v.demand_mw>=0&&v.demand_mw<=10000&&v.demand_mw%10===0&&Number.isFinite(v.multiplier_percent)&&v.multiplier_percent>=0&&v.multiplier_percent<=100&&Number.isInteger(v.multiplier_percent);}
function sync(v){v.branches_mw.forEach((n,i)=>$('branch-'+i).value=n);$('demand').value=v.demand_mw;$('multiplier').value=v.multiplier_percent;labels();}
function labels(){for(const id of ids)$(id+'-value').textContent=$(id).value;}
function input(){return {branches_mw:ids.slice(0,3).map(id=>Number($(id).value)),demand_mw:Number($('demand').value),multiplier_percent:Number($('multiplier').value)};}
function status(text,error=false){$('status').textContent=text;$('status').classList.toggle('error',error);}
function disable(){result=null;$('share').disabled=true;$('download').disabled=true;}
function compute(){clearTimeout(timer);labels();disable();latest++;if(ready){status('Computing scenario…');worker.postMessage({type:'evaluate',id:latest,input:input()});}}
const worker=new Worker(new URL('./worker.js',import.meta.url),{type:'module'});
const number=v=>(v===0?0:v).toLocaleString('en-US',{maximumFractionDigits:2});
worker.onmessage=({data})=>{if(data.type==='ready'){ready=true;compute();}else if(data.type==='error'&&data.id===undefined){ready=false;disable();status('Rust engine could not load. Reload to try again.',true);}else if(data.id===latest){if(data.type==='error'){status(data.message,true);return;}result=data.result;const b=result.baseline,s=result.scenario;$('total').textContent=number(b.incident_rating_mw)+' → '+number(s.incident_rating_mw);$('remaining').textContent=number(b.remaining_after_largest_loss_mw)+' → '+number(s.remaining_after_largest_loss_mw);$('margin').textContent='After largest loss: '+number(b.loss_margin_mw)+' → '+number(s.loss_margin_mw)+' MW. Intact: '+number(b.intact_margin_mw)+' → '+number(s.intact_margin_mw)+' MW.';['a','b','c'].forEach((id,i)=>$(id+'-rating').textContent=id.toUpperCase()+' · '+number(s.effective_branches_mw[i])+' MW');$('load-label').textContent=number(result.input.demand_mw)+' MW assumed';$('share').disabled=false;$('download').disabled=false;status('Ready · Rust calculation '+data.ms.toFixed(2)+' ms');}};
worker.onerror=()=>{ready=false;disable();status('Rust engine could not load. Reload to try again.',true);};
$('controls').addEventListener('submit',e=>e.preventDefault());
for(const id of ids)$(id).addEventListener('input',()=>{labels();disable();latest++;clearTimeout(timer);timer=setTimeout(compute,80);});
$('controls').addEventListener('reset',()=>setTimeout(()=>{sync(defaults);history.replaceState(null,'',location.pathname);compute();},0));
$('reinforce').onclick=()=>{const value=input();value.branches_mw[1]=Math.min(5000,value.branches_mw[1]+500);sync(value);compute();};
$('share').onclick=async()=>{if(!result)return;const url=new URL(location.href);url.search='';url.hash='';url.searchParams.set('scenario',JSON.stringify(result.input));history.replaceState(null,'',url);try{await navigator.clipboard.writeText(url.href);status('Scenario link copied.');}catch{status('Scenario link is in the address bar.');}};
$('download').onclick=()=>{if(!result)return;const url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)+'\n'],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download='pylon-scenario.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
let initial=defaults;try{const raw=new URLSearchParams(location.search).get('scenario');if(raw){if(raw.length>4096)throw Error();const value=JSON.parse(raw);if(!valid(value))throw Error();initial=value;}}catch{status('Invalid scenario; showing synthetic baseline.');}sync(initial);worker.postMessage({type:'init'});
