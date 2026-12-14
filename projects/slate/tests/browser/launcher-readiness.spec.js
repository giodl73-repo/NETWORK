import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded graph reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/slate-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="SLATE" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='SLATE'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='/SLATE/';
  </script>`,
 }));
 const wasm='**/pkg/slate_web.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('/slate-embed');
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
 expect(report.synthetic).toBe(true);
 expect(report.current).toEqual(report.baseline);
 expect(report.current.metrics.path_connected_to_destination).toBe(true);
 await frame.locator('#outage').press('Enter');
 const outage=JSON.parse(await download());
 expect(outage.current.metrics.path_connected_to_destination).toBe(false);
 expect(outage.current.not_assessed.staffed_instruction).toBeNull();

 await frame.locator('#editor summary').press('Enter');
 await frame.locator('#input').fill('{}');
 await frame.locator('#compare').press('Enter');
 await expect(frame.locator('#status')).toContainText('Cannot compare');
 await expect(frame.locator('#results')).toBeHidden();
 await expect(frame.locator('#download')).toBeDisabled();
 await expect(engine).toHaveText('ready');

 await frame.locator('#reset').press('Enter');
 await expect(frame.locator('#status')).toContainText('Comparison ready');
 expect(await download()).toBe(original);
});
