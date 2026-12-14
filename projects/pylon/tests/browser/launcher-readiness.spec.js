import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded capacity comparison reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/pylon-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="PYLON" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='PYLON'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='/PYLON/';
  </script>`,
 }));
 const wasm='**/pkg/pylon_web_bg.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('/pylon-embed');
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
 expect(report.scenario.remaining_after_largest_loss_mw).toBe(2000);
 await frame.locator('#reinforce').press('Enter');
 await expect(frame.locator('#remaining')).toHaveText('2,000 → 2,500');
 expect(JSON.parse(await download()).scenario.loss_margin_mw).toBe(0);

 await frame.getByRole('button',{name:'Reset',exact:true}).press('Enter');
 await expect(frame.locator('#remaining')).toHaveText('2,000 → 2,000');
 expect(await download()).toBe(original);
});
