const $=id=>document.getElementById(id);
const make=(tag,text)=>{const el=document.createElement(tag);el.textContent=text;return el;};
const ids=['wastewater','stormwater','nonpoint','decentralized'];
let worker,ready=false,revision=0,timer,canonical;
function state(text){$('source-status').textContent=text;}
function invalidate(text){revision++;clearTimeout(timer);canonical=null;$('source-results').hidden=true;$('source-download').disabled=true;if(text)state(text);}
function stop(text){ready=false;worker?.terminate();invalidate(text);for(const id of ['source-compare','source-reset','source-subset',...ids.map(id=>'source-'+id)])$(id).disabled=true;}
function controls(selected){for(const id of ids)$('source-'+id).checked=selected.includes(id);$('source-input').value=JSON.stringify({view:'cwns-needs-composition',selected_categories:selected},null,2);}
function compare(){if(!ready)return;invalidate('Reconciling frozen reported needs in Rust WebAssembly…');const input=$('source-input').value;if(new TextEncoder().encode(input).length>65536){state('Query exceeds 64 KiB. Reset or shorten the query.');return;}worker.postMessage({type:'evaluate',id:revision,input});timer=setTimeout(()=>stop('Source query timed out. Reload to retry.'),10000);}
const amount=value=>`$${(value/10).toFixed(1)}B`;
function render(result){
 controls(result.selection.category_ids);
 $('source-context').textContent=`National reported capital needs · assessed ${result.source.assessment_date} · ${result.source.price_basis} · ${result.source.planning_horizon_years}-year planning horizon · EPA ${result.source.publication}.`;
 $('source-selected').textContent=amount(result.selection.amount_tenths_billion);$('source-unselected').textContent=amount(result.selection.unselected_tenths_billion);$('source-total').textContent=amount(result.source.total_tenths_billion);
 $('source-share').textContent=`Derived selected share: ${(result.selection.derived_share_basis_points/100).toFixed(2)}% of the reported total. This ratio uses rounded published amounts; source whole-percent shares stay separate below.`;
 $('source-empty').hidden=!result.selection.empty;
 $('source-rows').replaceChildren(...result.categories.map(category=>{const row=document.createElement('tr'),th=make('th',category.title);th.scope='row';row.append(th,make('td',category.published_amount),make('td',`${category.published_share_percent}%`),make('td',category.selected?'Included':'Excluded'));return row;}));
 $('source-custody').textContent=`Captured ${result.source.captured_at}; original PDF SHA-256 ${result.source.raw_sha256}. Verified with ${result.source.parser} at build time.`;
 $('source-excerpts').replaceChildren(...result.source.source_excerpts.map(excerpt=>make('li',`PDF page ${excerpt.page}: ${excerpt.text}`)));
 $('source-unknowns').replaceChildren(...Object.keys(result.not_assessed).map(key=>make('li',`${key.replaceAll('_',' ')}: not assessed (null)`)));
 $('source-results').hidden=false;$('source-download').disabled=false;state('Source composition ready. Selected plus unselected matches the reported total.');
}
for(const id of ids)$('source-'+id).addEventListener('change',()=>{controls(ids.filter(id=>$('source-'+id).checked));compare();});
$('source-input').addEventListener('input',()=>invalidate('Query changed. Compare to refresh.'));
$('source-compare').addEventListener('click',compare);$('source-reset').addEventListener('click',()=>{controls(ids);compare();});$('source-subset').addEventListener('click',()=>{controls(['wastewater','decentralized']);compare();});
$('source-download').addEventListener('click',()=>{if(!canonical)return;const url=URL.createObjectURL(new Blob([canonical],{type:'application/json'})),a=document.createElement('a');a.href=url;a.download='drain-cwns-composition.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});
controls(ids);
try{worker=new Worker(new URL('./worker.js',import.meta.url),{type:'module'});timer=setTimeout(()=>stop('Unable to load source Rust WebAssembly. Reload to retry.'),15000);worker.onerror=()=>stop('Unable to load source Rust WebAssembly. Reload to retry.');worker.onmessage=({data})=>{if(!ready&&data.type==='error'){stop(`Unable to load source Rust WebAssembly: ${data.error}`);return;}if(data.type==='ready'){clearTimeout(timer);ready=true;for(const id of ['source-compare','source-reset','source-subset',...ids.map(id=>'source-'+id)])$(id).disabled=false;compare();return;}if(data.id!==revision)return;clearTimeout(timer);if(!data.ok){invalidate(`Cannot inspect source: ${data.error}`);return;}canonical=data.canonical;render(data.result);};worker.postMessage({type:'init'});}catch{stop('Unable to load source Rust WebAssembly. Reload to retry.');}
