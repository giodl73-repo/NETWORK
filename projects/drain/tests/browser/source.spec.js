import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
async function ready(page){await page.goto('/DRAIN/');await expect(page.locator('#source-status')).toContainText('Source composition ready');await expect(page.locator('#status')).toContainText('Comparison ready');}
async function download(page){const [file]=await Promise.all([page.waitForEvent('download'),page.locator('#source-download').click()]);return readFileSync(await file.path(),'utf8');}

test('actual WASM matches four native source results and exact download bytes',async({page})=>{
 await ready(page);const refs=JSON.parse(readFileSync('.cache/cwns-native-results.json','utf8'));
 const actual=await page.evaluate(async refs=>new Promise((resolve,reject)=>{const worker=new Worker('./worker.js',{type:'module'}),values=[];const timer=setTimeout(()=>{worker.terminate();reject(Error('parity timeout'));},10000);worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(Error('worker error'));};worker.onmessage=({data})=>{if(data.type==='ready')worker.postMessage({type:'evaluate',id:0,input:refs[0].input});else if(data.ok){values.push(data.canonical);if(values.length===refs.length){clearTimeout(timer);worker.terminate();resolve(values);}else worker.postMessage({type:'evaluate',id:values.length,input:refs[values.length].input});}else{clearTimeout(timer);worker.terminate();reject(Error(data.error));}};worker.postMessage({type:'init'});}),refs);
 expect(actual).toEqual(refs.map(r=>r.canonical));expect(await download(page)).toBe(refs[0].canonical);await expect(page.locator('#source-rows tr')).toHaveCount(4);
});

test('category controls separate rounded published shares from derived ratios and leave the graph independent',async({page})=>{
 await ready(page);const graph=await page.locator('#metric-rows').textContent();
 for(const id of ['stormwater','nonpoint','decentralized'])await page.locator('#source-'+id).uncheck();
 await expect(page.locator('#source-selected')).toHaveText('$345.7B');await expect(page.locator('#source-unselected')).toHaveText('$284.4B');await expect(page.locator('#source-share')).toContainText('54.86%');
 const result=JSON.parse(await download(page));expect(result.selection.amount_tenths_billion).toBe(3457);expect(result.categories[0].published_share_percent).toBe(55);expect(result.selection.derived_share_basis_points).toBe(5486);expect(result.source.price_basis).toBe('January 2022 USD');expect(result.source.planning_horizon_years).toBe(20);expect(await page.locator('#metric-rows').textContent()).toBe(graph);
});

test('subset preset, empty selection and reset preserve all source rows and fiscal holds',async({page})=>{
 await ready(page);await page.locator('#source-subset').click();await expect(page.locator('#source-selected')).toHaveText('$420.4B');await expect(page.locator('#source-share')).toContainText('66.72%');
 await page.locator('#source-wastewater').uncheck();await page.locator('#source-decentralized').uncheck();await expect(page.locator('#source-selected')).toHaveText('$0.0B');await expect(page.locator('#source-empty')).toBeVisible();await expect(page.locator('#source-total')).toHaveText('$630.1B');
 const result=JSON.parse(await download(page));expect(result.selection.empty).toBe(true);expect(result.categories).toHaveLength(4);expect(result.source.limitations.tribal_wastewater_needs_included).toBe(false);expect(result.source.limitations.additional_federal_funding_request).toBe(false);expect(result.method.annualized).toBe(false);expect(result.method.budget_ledger_mapped).toBe(false);expect(Object.values(result.not_assessed)).toEqual(Array(8).fill(null));expect(Object.values(result.authority)).toEqual(Array(6).fill(false));
 await page.locator('#source-reset').click();await expect(page.locator('#source-selected')).toHaveText('$630.1B');await expect(page.locator('#source-empty')).toBeHidden();
});

test('invalid bounded source queries clear stale output and recover without editing amounts',async({page})=>{
 await ready(page);await page.locator('#source-editor summary').click();
 for(const query of ['{',JSON.stringify({view:'cwns-needs-composition',selected_categories:['unknown']}),JSON.stringify({view:'cwns-needs-composition',selected_categories:['wastewater','wastewater']}),JSON.stringify({view:'cwns-needs-composition',selected_categories:[],amount:1}),JSON.stringify({view:'cwns-needs-composition',selected_categories:null}),'x'.repeat(65537)]){
  await page.locator('#source-input').fill(query);await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();await page.locator('#source-compare').click();await expect(page.locator('#source-status')).toContainText(query.length>65536?'exceeds 64 KiB':'Cannot inspect source');
 }
 await page.locator('#source-reset').click();await expect(page.locator('#source-status')).toContainText('Source composition ready');expect(JSON.parse(await download(page)).source.total_tenths_billion).toBe(6301);
});

test('original PDF hash, source limitations, mobile keyboard and artifact routes work under prefix',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.setViewportSize({width:390,height:844});await ready(page);
 await page.locator('#source-compare').focus();await page.keyboard.press('Tab');await expect(page.locator('#source-reset')).toBeFocused();await page.keyboard.press('Enter');await expect(page.locator('#source-status')).toContainText('Source composition ready');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 const custody=await (await page.request.get('/DRAIN/sources/custody.json')).json();const raw=await (await page.request.get('/DRAIN/sources/2022-cwns-summary.pdf')).body();expect(raw.subarray(0,4).toString()).toBe('%PDF');expect(raw.length).toBe(custody.bytes);expect(createHash('sha256').update(raw).digest('hex')).toBe(custody.sha256);
 const summary=await (await page.request.get('/DRAIN/cwns-summary.json')).json();expect(summary.categories).toHaveLength(4);expect(summary.publication).toBe('832F24005');await expect(page.locator('#cwns-source')).toContainText('Tribal wastewater needs are excluded');await expect(page.locator('#cwns-source')).toContainText('not a request for additional federal funding');
 for(const file of ['SOURCE-NOTICE.txt','pkg/drain_web.wasm','LICENSE','THIRD-PARTY-LICENSES.txt'])expect((await page.request.get('/DRAIN/'+file)).ok()).toBe(true);
 const provenance=await (await page.request.get('/DRAIN/provenance.json')).json();expect(provenance.tasks).toHaveLength(2);if(process.env.CI||process.env.VERIFY_CLEAN_PROVENANCE)expect(provenance.dirty).toBe(false);expect(errors).toEqual([]);
});

test('source worker failure preserves the original PDF route and no stale output',async({page})=>{
 await page.route('**/*.wasm',route=>route.abort());await page.goto('/DRAIN/');await expect(page.locator('#source-status')).toContainText('Unable to load source Rust WebAssembly');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();await expect(page.getByRole('link',{name:'Original EPA summary (PDF)'})).toBeVisible();
});
