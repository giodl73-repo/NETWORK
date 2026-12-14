import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded freight explorer reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/route-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="ROUTE" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='ROUTE'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='/ROUTE/';
  </script>`,
 }));
 const wasm='**/pkg/route_web_bg.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('/route-embed');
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
 expect(report.model).toBe('route-fixed-corridor-v1');
 expect(report.input.capacity_pct).toBe(100);
 await frame.locator('#capacity').press('ArrowLeft');
 await expect(frame.locator('#capacity-value')).toHaveText('95%');
 expect(JSON.parse(await download()).input.capacity_pct).toBe(95);

 await frame.locator('#target').fill('0');
 await expect(frame.locator('#status')).toContainText('between 1 and 48');
 await expect(frame.locator('#download')).toBeDisabled();
 await expect(engine).toHaveText('ready');

 await frame.getByRole('button',{name:'Reset',exact:true}).press('Enter');
 await expect(frame.locator('#status')).toContainText('Ready');
 expect(await download()).toBe(original);
});
