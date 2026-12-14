import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded market comparison reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/turf-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="TURF" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='TURF'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='./';
  </script>`,
 }));
 const wasm='**/pkg/turf_market_workbench_bg.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('./turf-embed');
 const engine=page.locator('#engine');
 const frame=page.frameLocator('iframe');
 await expect(engine).toHaveText('error');
 await expect(frame.locator('#report-download')).toBeDisabled();

 await page.unroute(wasm);
 await frame.locator('#restart').press('Enter');
 await expect(engine).toHaveText('ready');
 const download=async()=>{
  const button=frame.locator('#report-download');
  await expect(button).toBeEnabled();
  const pending=page.waitForEvent('download');
  await button.press('Enter');
  return readFile(await (await pending).path(),'utf8');
 };
 const original=await download();
 const report=JSON.parse(original);
 expect(report.ok).toBe(true);
 expect(report.packet.catchments[0].assigned_store_id).toBe('a');

 await frame.locator('#stores').fill('');
 await expect(frame.locator('#report-download')).toBeDisabled();
 await frame.locator('#inspect').press('Enter');
 await expect(frame.locator('#status')).toContainText('Input rejected');
 expect(JSON.parse(await download()).ok).toBe(false);
 await expect(frame.locator('#json')).toBeDisabled();
 await expect(engine).toHaveText('ready');

 await frame.locator('#example').press('Enter');
 await expect(frame.locator('#file-status')).toContainText('loaded atomically');
 await frame.locator('#inspect').press('Enter');
 await expect(frame.locator('#status')).toContainText('Packet calculated');
 expect(await download()).toBe(original);
});
