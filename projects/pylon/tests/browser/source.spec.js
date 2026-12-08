import {test,expect} from '@playwright/test';
import fs from 'node:fs/promises';
import crypto from 'node:crypto';
const referencePath=process.env.PYLON_SOURCE_REFERENCES||'.cache/source-references.json';
async function ready(page){await page.goto('/PYLON/#historical-source');await expect(page.locator('#source-status')).toContainText('Ready');}
async function result(page){const pending=page.waitForEvent('download');await page.locator('#source-download').click();return JSON.parse(await fs.readFile(await(await pending).path(),'utf8'));}
test('historical source actual WASM matches four native queries and four pre-change synthetic results',async({page})=>{
 await ready(page);const refs=JSON.parse(await fs.readFile(referencePath,'utf8'));
 const actual=await page.evaluate(async refs=>{const m=await import('./pkg/pylon_web.js');await m.default();return {queries:refs.queries.map(q=>m.inspect_source_json(q.input)),legacy:refs.legacy.map(q=>m.evaluate_json(q.input))};},refs);
 expect(actual.queries).toEqual(refs.queries.map(q=>q.canonical));expect(actual.legacy).toEqual(refs.legacy.map(q=>q.canonical));
});
test('historical views retain original transcription, proposal denominator and operational holds',async({page})=>{
 await ready(page);const fixture=await(await page.request.get('/PYLON/sources/historical-transfer.json')).json();
 for(const [view,count] of [['summary',2],['before',1],['proposal',1],['change',0]]){
  await page.locator('#source-view').selectOption(view);await expect(page.locator('#source-status')).toContainText('Ready');await expect(page.locator('#source-rows tr')).toHaveCount(count);
  const d=await result(page);expect(d.source).toEqual(fixture);expect(d.source.document_vintage).toBe('2014-08');expect(d.source.direction).toBe('north-to-south');expect(d.scope.document_count).toBe(1);expect(d.scope.first_public_run_promoted).toBe(false);expect(d.scope.old_reference_capture_reverified).toBe(false);expect(Object.values(d.authority)).toEqual(Array(7).fill(false));expect(Object.values(d.unobserved)).toEqual(Array(3).fill(null));
  if(view==='summary'||view==='change'){expect(d.comparison.proposed_increment_mw).toBe(120);expect(d.comparison.denominator_mw).toBe(3100);expect(d.comparison.percent_of_before).toBeCloseTo(120/3100*100,12);await expect(page.locator('#source-change')).toContainText('3.87%');}else expect(d.comparison).toBe(null);
  await expect(page.locator('#source-hold')).toContainText('Historical proposal only');await expect(page.locator('#source-hold')).toContainText('remains held');
 }
});
test('invalid and oversized source edits clear stale results and reset without changing synthetic grid',async({page})=>{
 await ready(page);await expect(page.locator('#status')).toContainText('Ready');const old=await page.locator('#total').textContent();await page.getByText('Query as JSON',{exact:true}).click();
 for(const query of ['{"view":"current"}','{"view":"before","demand_mw":1}','{"date":"2026"}','x'.repeat(4097)]){
  await page.locator('#source-query').fill(query);await expect(page.locator('#source-download')).toBeDisabled();await expect(page.locator('#source-results')).toBeHidden();await page.getByRole('button',{name:'Inspect source',exact:true}).click();await expect(page.locator('#source-status')).toContainText('Invalid source query');await expect(page.locator('#source-download')).toBeDisabled();
 }
 await page.locator('#source-reset').click();await expect(page.locator('#source-status')).toContainText('Ready');await expect(page.locator('#source-rows tr')).toHaveCount(2);await expect(page.locator('#total')).toHaveText(old);
});
test('mobile keyboard, exact original PDF and metadata hashes, no publisher calls and failed worker',async({page})=>{
 const external=[];page.on('request',r=>{if(/^https?:/.test(r.url())&&!['127.0.0.1','giodl73-repo.github.io'].includes(new URL(r.url()).hostname))external.push(r.url());});
 await page.setViewportSize({width:390,height:844});await ready(page);await page.locator('#source-view').focus();await page.keyboard.press('ArrowDown');await page.keyboard.press('Enter');await expect(page.locator('#source-view')).toHaveValue('before');await expect(page.locator('#source-status')).toContainText('Ready');
 const region=page.getByRole('region',{name:'Historical document quantities',exact:true});await region.focus();await page.keyboard.press('ArrowRight');await expect.poll(()=>region.evaluate(el=>el.scrollLeft)).toBeGreaterThan(0);expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 const custody=await(await page.request.get('/PYLON/source-custody.json')).json();expect(custody.artifacts).toHaveLength(4);expect(custody.current_operating_limit_verified).toBe(false);
 for(const a of custody.artifacts){const response=await page.request.get('/PYLON/'+a.path);expect(response.ok()).toBe(true);const bytes=await response.body();expect(bytes.length).toBe(a.bytes);expect(crypto.createHash('sha256').update(bytes).digest('hex')).toBe(a.sha256);if(a.path.endsWith('.pdf'))expect(bytes.subarray(0,5).toString()).toBe('%PDF-');else expect(bytes.includes(Buffer.from('\r\n'))).toBe(false);}
 expect(external).toEqual([]);await page.route('**/source-worker.js',r=>r.abort());await page.reload();await expect(page.locator('#source-status')).toContainText(/could not load|timed out/);await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();await expect(page.locator('#status')).toContainText('Ready');
});
