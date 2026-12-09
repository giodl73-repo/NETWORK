/* Usage: node tools/check-workbench-recovery.cjs PATH_TO_PLAYWRIGHT [CHROMIUM_EXECUTABLE] */
const assert = require("node:assert/strict");
const path = require("node:path");
const { chromium } = require(path.resolve(process.argv[2]));
const { portfolios } = require("../web/catalog.mjs");

async function openProject(page, portfolio, id) {
  const entry = portfolios[portfolio].find((project) => project.id === id);
  assert.ok((await page.goto(entry.workbench, { timeout: 20000 })).ok(), id);
}

async function checkInputRecovery(page, example, input, change) {
  const load = page.locator(`[data-example="${example}"]`);
  await load.click();
  const field = page.locator(input);
  const initial = JSON.parse(await field.inputValue());
  await field.fill(JSON.stringify(change(initial)));
  await page.locator("#run").click();
  await page.locator("#error").waitFor();
  assert.ok(await page.locator("#results").isHidden());
  await load.click();
  await page.locator("#run").click();
  await page.locator("#results").waitFor();
  assert.ok(await page.locator("#error").isHidden());
}

async function main() {
  const browser = await chromium.launch({ executablePath: process.argv[3] });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
    page.setDefaultTimeout(12_000);

    await openProject(page, "mdview", "MDPATH");
    await page.locator('[data-example="numeric-stale"]').click();
    await page.locator("#run").click();
    await page.locator("#error").waitFor();
    assert.match(await page.locator("#diagnostic").textContent(), /NumericUriStale/);
    assert.ok(await page.locator("#results").isHidden());
    await page.locator('[data-example="named"]').click();
    await page.locator("#run").click();
    await page.locator("#results").waitFor();
    assert.ok(await page.locator("#error").isHidden());
    console.log("MDPATH stale address and recovery passed");

    await openProject(page, "lattice", "LATTICE");
    const budget = page.locator("#budget");
    await page.waitForFunction(() => !document.querySelector("#budget").disabled);
    await budget.press("Home");
    await budget.press("ArrowRight");
    await page.getByText("Cannot close context", { exact: true }).waitFor();
    assert.ok(await page.locator("#raw-export").isDisabled());
    await budget.press("End");
    await page.waitForFunction(() => !document.querySelector("#raw-export").disabled);
    console.log("LATTICE budget failure and recovery passed");

    await openProject(page, "graph", "RLINE");
    await checkInputRecovery(page, "graph", "#request", (input) => ({ ...input, source: 999 }));
    console.log("RLINE unknown source and recovery passed");

    await openProject(page, "charter", "SCENARIUM");
    await checkInputRecovery(page, "improved", "#candidate", (input) => ({ ...input, schema: "unsupported" }));
    console.log("SCENARIUM unknown schema and recovery passed");
  } finally {
    await browser.close();
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
