import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
async function ready(page){await page.goto('/BASIN/');await expect(page.locator('#source-status')).toContainText('Source comparison ready');await expect(page.locator('#status')).toContainText('Comparison ready');}
async function download(page){const [file]=await Promise.all([page.waitForEvent('download'),page.locator('#source-download').click()]);return readFileSync(await file.path(),'utf8');}

test('actual WASM matches four native canonical source results and exact download bytes',async({page})=>{
 await ready(page);const refs=JSON.parse(readFileSync('.cache/usgs-native-results.json','utf8'));
 const actual=await page.evaluate(async refs=>new Promise((resolve,reject)=>{const worker=new Worker('./worker.js',{type:'module'}),values=[];const timer=setTimeout(()=>{worker.terminate();reject(Error('parity timeout'));},10000);worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(Error('worker error'));};worker.onmessage=({data})=>{if(data.type==='ready')worker.postMessage({type:'evaluate',id:0,input:refs[0].input});else if(data.ok){values.push(data.canonical);if(values.length===refs.length){clearTimeout(timer);worker.terminate();resolve(values);}else worker.postMessage({type:'evaluate',id:values.length,input:refs[values.length].input});}else{clearTimeout(timer);worker.terminate();reject(Error(data.error));}};worker.postMessage({type:'init'});}),refs);
 expect(actual).toEqual(refs.map(r=>r.canonical));expect(await download(page)).toBe(refs[0].canonical);await expect(page.locator('#source-rows tr')).toHaveCount(7);
});

test('annual coverage and derived means retain independent unknowns and graph ratings',async({page})=>{
 await ready(page);const graph=await page.locator('#metric-rows').textContent();const result=JSON.parse(await download(page));
 expect(result.from.start).toBe('2022-10-01');expect(result.to.end).toBe('2024-09-30');expect(result.from.metrics.expected_days).toBe(365);expect(result.to.metrics.approved_days).toBe(366);expect(result.to.metrics.mean_daily_cfs).toBeCloseTo(10402.103825136612,8);expect(result.change_mean_daily_cfs).toBeCloseTo(-1656.964668014074,8);expect(result.from.metrics.max_approved_daily_cfs).toBe(39600);
 expect(Object.values(result.not_assessed)).toEqual(Array(8).fill(null));expect(Object.values(result.authority).every(v=>v===false)).toBe(true);await expect(page.locator('#source-change')).toContainText('-1,656.96 cfs');
 await page.locator('#source-leap').click();await expect(page.locator('#source-context')).toContainText('2024-02-29');expect(await page.locator('#metric-rows').textContent()).toBe(graph);
});

test('matching months retain leap day and October belongs to the previous calendar year',async({page})=>{
 await ready(page);await page.locator('#source-leap').click();await expect(page.locator('#source-context')).toContainText('2024-02-29');let result=JSON.parse(await download(page));expect(result.from.metrics.expected_days).toBe(28);expect(result.to.metrics.expected_days).toBe(29);expect(result.to.days.at(-1).date).toBe('2024-02-29');
 await page.locator('#source-month').selectOption('10');await expect(page.locator('#source-context')).toContainText('2022-10-01 through 2022-10-31');result=JSON.parse(await download(page));expect(result.to.start).toBe('2023-10-01');
 await page.locator('#source-from').selectOption('2024');await expect(page.locator('#source-context')).not.toContainText('2022-10-01');expect(JSON.parse(await download(page)).change_mean_daily_cfs).toBe(0);
 await page.locator('#source-reset').click();await expect(page.locator('#source-context')).toContainText('2022-10-01 through 2023-09-30');
 await page.locator('#source-from').selectOption('2024');await page.locator('#source-to').selectOption('2023');await expect(page.locator('#source-to-heading')).toHaveText('WY2023');expect(JSON.parse(await download(page)).change_mean_daily_cfs).toBeCloseTo(1656.964668014074,8);
});

test('invalid bounded queries clear stale results and recover without editing observations',async({page})=>{
 await ready(page);await page.locator('#source-editor summary').click();
 for(const query of ['{',JSON.stringify({view:'usgs-flow-comparison',from_water_year:2022,to_water_year:2024,month:0}),JSON.stringify({view:'usgs-flow-comparison',from_water_year:2023,to_water_year:2024,month:13}),JSON.stringify({view:'usgs-flow-comparison',from_water_year:2023,to_water_year:2024,month:0,allocation:true}),'x'.repeat(65537)]){
  await page.locator('#source-input').fill(query);await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();await page.locator('#source-compare').click();await expect(page.locator('#source-status')).toContainText(query.length>65536?'exceeds 64 KiB':'Cannot compare source');
 }
 await page.locator('#source-reset').click();await expect(page.locator('#source-status')).toContainText('Source comparison ready');expect(JSON.parse(await download(page)).from.metrics.approved_days).toBe(365);
});

test('original hashes, daily qualifiers, mobile keyboard and source routes work under prefix',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.setViewportSize({width:390,height:844});await ready(page);
 await page.locator('#source-compare').focus();await page.keyboard.press('Tab');await expect(page.locator('#source-reset')).toBeFocused();await page.keyboard.press('Enter');await expect(page.locator('#source-status')).toContainText('Source comparison ready');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 const custody=await (await page.request.get('/BASIN/sources/custody.json')).json();for(const capture of custody.captures){const response=await page.request.get('/BASIN/sources/'+capture.file);expect(response.ok()).toBe(true);const raw=await response.body();expect(raw.length).toBe(capture.bytes);expect(createHash('sha256').update(raw).digest('hex')).toBe(capture.sha256);}
 const summary=await (await page.request.get('/BASIN/usgs-summary.json')).json();expect(summary.days).toHaveLength(731);expect(summary.statistic).toBe('00003');
 await page.getByText('Inspect published daily values and qualifiers',{exact:true}).click();await expect(page.locator('#source-daily tbody tr')).toHaveCount(731);await expect(page.locator('#source-qualifiers')).toContainText('Approved for publication');await page.getByText('Inspect published daily values and qualifiers',{exact:true}).click();
 for(const file of ['SOURCE-NOTICE.txt','pkg/basin_web.wasm','LICENSE','THIRD-PARTY-LICENSES.txt'])expect((await page.request.get('/BASIN/'+file)).ok()).toBe(true);
 const provenance=await (await page.request.get('/BASIN/provenance.json')).json();expect(provenance.tasks).toHaveLength(2);if(process.env.CI||process.env.VERIFY_CLEAN_PROVENANCE)expect(provenance.dirty).toBe(false);expect(errors).toEqual([]);
});

test('source worker failure preserves evidence routes and no stale output',async({page})=>{
 await page.route('**/*.wasm',route=>route.abort());await page.goto('/BASIN/');await expect(page.locator('#source-status')).toContainText('Unable to load source Rust WebAssembly');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();await expect(page.getByRole('link',{name:'Original WY2023 response'})).toBeVisible();
});
