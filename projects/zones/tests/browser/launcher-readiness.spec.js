import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded zone evaluator reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/zones-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="ZONES" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='ZONES'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='/ZONES/';
  </script>`,
 }));
 const wasm='**/pkg/zones_web_bg.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('/zones-embed');
 const engine=page.locator('#engine');
 const frame=page.frameLocator('iframe');
 await expect(engine).toHaveText('error');
 await expect(frame.locator('#export')).toBeDisabled();

 await page.unroute(wasm);
 await frame.locator('#retry').press('Enter');
 await expect(engine).toHaveText('ready');
 const download=async()=>{
  const button=frame.locator('#export');
  await expect(button).toBeEnabled();
  const pending=page.waitForEvent('download');
  await button.press('Enter');
  return readFile(await (await pending).path(),'utf8');
 };
 const original=await download();
 const report=JSON.parse(original);
 expect(report.report.all_zones_connected).toBe(true);
 await frame.locator('#unit-1').selectOption('1');
 await frame.locator('#unit-3').selectOption('0');
 await expect(frame.locator('#verdict')).toHaveText('Disconnected zones');
 expect(JSON.parse(await download()).report.moved_population).toBe(150);

 await frame.locator('#reset').press('Enter');
 await expect(frame.locator('#error')).toHaveText('6.62');
 expect(await download()).toBe(original);
});
