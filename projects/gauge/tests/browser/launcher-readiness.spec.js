import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded frequency explorer reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/gauge-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="GAUGE" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='GAUGE'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='/GAUGE/';
  </script>`,
 }));
 const wasm='**/pkg/gauge_web_bg.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('/gauge-embed');
 const engine=page.locator('#engine');
 const frame=page.frameLocator('iframe');
 await expect(engine).toHaveText('error');
 await expect(frame.locator('#download')).toBeDisabled();

 await page.unroute(wasm);
 await frame.locator('#retry').press('Enter');
 await expect(engine).toHaveText('ready');
 const download=async()=>{
  const button=frame.locator('#download');
  await expect(button).toBeEnabled();
  const pending=page.waitForEvent('download');
  await button.press('Enter');
  return readFile(await (await pending).path(),'utf8');
 };
 const original=await download();
 const report=JSON.parse(original);
 expect(report.model).toBe('gauge-frequency-v2');
 expect(report.input.round_trips).toBe(1);
 await frame.locator('#trips').press('End');
 await expect(frame.locator('#below')).toHaveText('8 → 7');
 expect(JSON.parse(await download()).input.round_trips).toBe(32);

 await frame.getByRole('button',{name:'Reset',exact:true}).press('Enter');
 await expect(frame.locator('#below')).toHaveText('8 → 8');
 expect(await download()).toBe(original);
});
