import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded source reports failure and readiness and restores the reset export', async ({page}) => {
 await page.setViewportSize({width:390, height:844});
 await page.route('**/shield-embed', route => route.fulfill({
  contentType:'text/html',
  body:`<output id="engine"></output><iframe title="SHIELD" style="width:100%"></iframe>
  <script>
   const frame=document.querySelector('iframe');
   window.addEventListener('message', event => {
    if(event.source===frame.contentWindow && event.origin===location.origin &&
       event.data?.type==='portfolio.workbench.status.v1' && event.data.project==='SHIELD'){
     document.querySelector('#engine').textContent=event.data.state;
    }
   });
   frame.src='/SHIELD/';
  </script>`,
 }));
 const wasm='**/pkg/shield_web.wasm';
 await page.route(wasm, route => route.fulfill({status:503}));
 await page.goto('/shield-embed');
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
 expect(report.native_baseline.national_result.total_medicare_registered_hospitals).toBe(5432);
 await frame.locator('#view').selectOption('rurality');
 const rurality=JSON.parse(await download());
 expect(rurality.native_baseline.join_result.unmatched_facilities).toBe(72);
 expect(rurality.held_pack.service_floors.access).toBeNull();

 await frame.locator('#editor summary').press('Enter');
 await frame.locator('#input').fill('{"view":"footprint","jurisdiction":"XX"}');
 await frame.locator('#compare').press('Enter');
 await expect(frame.locator('#status')).toContainText('Cannot query');
 await expect(frame.locator('#results')).toBeHidden();
 await expect(frame.locator('#download')).toBeDisabled();
 await expect(engine).toHaveText('ready');

 await frame.locator('#reset').press('Enter');
 await expect(frame.locator('#status')).toContainText('Source ready');
 expect(await download()).toBe(original);
});
