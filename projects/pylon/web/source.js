const $=id=>document.getElementById('source-'+id);
const worker=new Worker(new URL('./source-worker.js',import.meta.url),{type:'module'});
let ready=false,revision=0,canonical=null,watchdog;
function state(message,error=false){$('status').textContent=message;$('status').classList.toggle('error',error);}
function clear(){canonical=null;$('download').disabled=true;$('results').hidden=true;$('rows').replaceChildren();clearTimeout(watchdog);revision++;}
function fail(message){ready=false;clear();worker.terminate();state(message,true);}
function inspect(){clear();if(!ready)return;state('Inspecting historical document…');worker.postMessage({type:'inspect',id:revision,query:$('query').value});watchdog=setTimeout(()=>fail('Historical-source engine timed out. Reload to try again.'),15000);}
const number=v=>v.toLocaleString('en-US',{maximumFractionDigits:2});
function render(raw){const d=JSON.parse(raw),s=d.source;canonical=raw;
 $('context').textContent=s.publisher+' · '+s.document_id+' · '+s.document_vintage+' · '+s.direction+' · '+s.locator+'. One document, not a measured time series.';
 $('rows').replaceChildren(...d.rows.map(r=>{const tr=document.createElement('tr');for(const v of [r.id==='before'?'Described pre-project capability':'Proposed capability',number(r.mw),r.label+' · '+r.basis]){const td=document.createElement('td');td.textContent=v;tr.append(td);}return tr;}));
 const c=d.comparison;$('change').hidden=!c;$('change').textContent=c?'Derived proposed increment: '+number(c.proposed_increment_mw)+' MW · '+number(c.percent_of_before)+'% of the '+number(c.denominator_mw)+' MW pre-project figure. '+c.basis+'.':'';
 $('capture').textContent='PDF retrieved '+s.retrieved_at_utc+' · '+number(s.pdf_bytes)+' original bytes · SHA-256 '+s.pdf_sha256+'. Hash custody identifies this retrieved document, not present-day operating data or the older reference’s historical capture.';
 $('results').hidden=false;$('download').disabled=false;state('Ready · historical source inspected by Rust');
}
worker.onmessage=({data})=>{if(data.type==='ready'){ready=true;inspect();return;}if(data.id===undefined){fail('Historical-source engine could not load: '+data.message);return;}if(data.id!==revision)return;clearTimeout(watchdog);if(data.type==='result'){try{render(data.canonical);}catch{clear();state('Invalid historical-source response.',true);}}else state('Invalid source query: '+data.message,true);};
worker.onerror=()=>fail('Historical-source engine could not load. Reload to try again.');
$('controls').addEventListener('submit',e=>{e.preventDefault();inspect();});
$('query').addEventListener('input',()=>{clear();state('Query changed. Inspect source to continue.');});
$('view').addEventListener('change',()=>{$('query').value=JSON.stringify({view:$('view').value});inspect();});
$('reset').addEventListener('click',()=>{$('view').value='summary';$('query').value='{"view":"summary"}';inspect();});
$('download').addEventListener('click',()=>{if(!canonical)return;const url=URL.createObjectURL(new Blob([canonical+'\n'],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download='pylon-historical-source.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});
watchdog=setTimeout(()=>fail('Historical-source engine timed out. Reload to try again.'),15000);worker.postMessage({type:'init'});
