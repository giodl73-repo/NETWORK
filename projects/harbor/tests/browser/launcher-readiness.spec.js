import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded comparison reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/harbor-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="HARBOR" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='HARBOR'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='/HARBOR/';
  </script>`,
 }));
 const wasm='**/pkg/harbor_web.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('/harbor-embed');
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
 expect(report.hypothetical).toBe(true);
 expect(report.current).toEqual(report.baseline);
 await expect(frame.locator('#metric-rows tr').first()).toContainText('Concentrated tail');
 await frame.locator('#systemic').press('Enter');
 await expect(frame.locator('#metric-rows tr').first()).toContainText('Systemic pattern');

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
