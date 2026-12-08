import {test,expect} from '@playwright/test';
import fs from 'node:fs/promises';
test('real WASM largest-loss arithmetic, reinforce, share and provenance export',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));const wasm=page.waitForResponse(r=>r.url().endsWith('.wasm'));await page.goto('/PYLON/');expect((await wasm).status()).toBe(200);await expect(page.locator('#remaining')).toHaveText('2,000 → 2,000');await expect(page.locator('#margin')).toContainText('-500 → -500 MW');
 await page.locator('#reinforce').click();await expect(page.locator('#remaining')).toHaveText('2,000 → 2,500');await expect(page.locator('#margin')).toContainText('-500 → 0 MW');
 await page.locator('#share').click();await expect(page).toHaveURL(/scenario=/);await page.reload();await expect(page.locator('#remaining')).toHaveText('2,000 → 2,500');
 const pending=page.waitForEvent('download');await page.locator('#download').click();const file=await pending;const json=JSON.parse(await fs.readFile(await file.path(),'utf8'));expect(json.input.branches_mw).toEqual([3100,1500,1000]);expect(json.reference.source_context).toContain('2014');expect(json.reference.held_claims).toContain('Physical flows, voltage and stability');expect(json.scenario.loss_margin_mw).toBe(0);
 await page.getByRole('button',{name:'Reset',exact:true}).click();await expect(page.locator('#remaining')).toHaveText('2,000 → 2,000');await expect(page.locator('#taxlane')).toHaveAttribute('href','https://giodl73-repo.github.io/TAXLANE/#evidence-environment-energy-natural-resources');
 const provenance=await (await page.request.get('/PYLON/provenance.json')).json();expect(provenance.commit).toMatch(/^[0-9a-f]{40}$/);expect(provenance.dirty).toBe(false);expect((await page.request.get('/PYLON/THIRD-PARTY-LICENSES.txt')).ok()).toBe(true);
 expect(errors).toEqual([]);
});
test('zero multiplier, keyboard and mobile retain units and scope',async({page})=>{
 await page.setViewportSize({width:390,height:844});await page.goto('/PYLON/');await expect(page.locator('#status')).toContainText('Ready');await page.locator('#multiplier').focus();await page.keyboard.press('Home');await expect(page.locator('#total')).toHaveText('5,100 → 0');await expect(page.locator('#remaining')).toHaveText('2,000 → 0');
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);await expect(page.getByText(/not a real grid model/)).toBeVisible();expect((await page.request.get('/PYLON/LICENSE')).status()).toBe(200);expect((await page.request.get('/PYLON/reference.json')).status()).toBe(200);
});
test('invalid query recovers and engine failure disables export',async({page})=>{
 await page.goto('/PYLON/?scenario='+encodeURIComponent(JSON.stringify({branches_mw:[5001,1000,1000],demand_mw:2500,multiplier_percent:100})));await expect(page.locator('#total')).toHaveText('5,100 → 5,100');
 await page.route('**/pkg/pylon_web_bg.wasm',route=>route.abort());await page.reload();await expect(page.locator('#status')).toContainText('could not load');await expect(page.locator('#download')).toBeDisabled();
});
test('reset before WASM readiness clears shared assumptions',async({page})=>{
 await page.route('**/pkg/pylon_web_bg.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,1000));await route.continue();});
 await page.goto('/PYLON/?scenario='+encodeURIComponent(JSON.stringify({branches_mw:[5000,2000,2000],demand_mw:3000,multiplier_percent:50})));await page.getByRole('button',{name:'Reset',exact:true}).click();await expect(page.locator('#total')).toHaveText('5,100 → 5,100');
});
