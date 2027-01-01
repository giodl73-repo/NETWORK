import { readFile, stat } from "node:fs/promises";
import { portfolios } from "../web/catalog.mjs";
import { quickstarts } from "../web/quickstarts.mjs";

const owners = {
  network: "NETWORK",
  taxlane: "TAXLANE",
  ruleyard: "RULEYARD",
  reel: "REEL",
  graph: "GRAPH",
  mdview: "MDKIT",
  charter: "CHARTER",
  annals: "ANNALS",
  radix: "RADIX",
  lattice: "LATTICE",
  canon: "CANON",
};

async function readCatalog(portfolio, repository) {
  if (portfolio === "network") {
    return JSON.parse(await readFile(new URL("../projects/catalog.json", import.meta.url)));
  }
  const url = new URL(`https://raw.githubusercontent.com/giodl73-repo/${repository}/main/projects/catalog.json`);
  const response = await fetch(url, { signal: AbortSignal.timeout(20_000) });
  if (!response.ok) {
    throw new Error(`${repository} catalog returned HTTP ${response.status}`);
  }
  return response.json();
}

async function checkGitHubTarget(target, directory) {
  const [owner, repo, view, ref, ...parts] = target.pathname.split("/").slice(1);
  if (target.origin !== "https://github.com" || !ref || !parts.length ||
      view !== (directory ? "tree" : "blob")) {
    throw new Error("expected a GitHub file or directory URL");
  }
  const path = parts.join("/");
  if (owner === "giodl73-repo" && repo === "NETWORK" && ref === "main") {
    const info = await stat(new URL(`../${path}`, import.meta.url));
    if (directory ? !info.isDirectory() : !info.isFile()) {
      throw new Error(directory ? "expected a directory" : "expected a file");
    }
    return;
  }
  const url = directory ? target : `https://raw.githubusercontent.com/${owner}/${repo}/${ref}/${path}`;
  const response = await fetch(url, {
    method: "HEAD",
    signal: AbortSignal.timeout(20_000),
  });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
}

const findings = await Promise.allSettled(
  Object.entries(owners).map(async ([portfolio, repository]) => {
    const catalog = await readCatalog(portfolio, repository);
    if (catalog.schema !== "portfolio.project-catalog.v1" || catalog.portfolio !== portfolio) {
      throw new Error(`${repository} catalog identity differs`);
    }
    const entries = portfolios[portfolio];
    const issues = [];
    for (const project of catalog.projects) {
      const matches = entries.filter((entry) => entry.id === project.id);
      if (matches.length !== 1) {
        issues.push(`${portfolio}/${project.id}: expected one launcher entry, found ${matches.length}`);
        continue;
      }
      const [entry] = matches;
      if (entry.source !== project.source || entry.path !== project.path || entry.workbench !== project.workbench) {
        issues.push(`${portfolio}/${project.id}: source, path, or workbench differs from host catalog`);
      }
    }
    return issues;
  }),
);

const issues = findings.flatMap((result) =>
  result.status === "fulfilled" ? result.value : [result.reason.message],
);
for (const [portfolio, entries] of Object.entries(portfolios)) {
  for (const entry of entries) {
    if (!Object.hasOwn(entry, "engineStatus")) continue;
    if (typeof entry.engineStatus !== "boolean") {
      issues.push(`${portfolio}/${entry.id}: engineStatus must be a boolean`);
    } else if (entry.engineStatus) {
      const { workbench } = entry;
      if (typeof workbench !== "string" ||
          !/^https:\/\/[^/?#\s]+/i.test(workbench) ||
          !URL.canParse(workbench) ||
          !new URL(workbench).hostname) {
        issues.push(`${portfolio}/${entry.id}: engineStatus requires an HTTPS workbench URL`);
      }
    }
  }
}
// Some preserved source entries refer to a separately hosted successor.
for (const entry of Object.values(portfolios).flat().filter(item => item.standalone)) {
  try {
    const url = new URL(entry.standalone);
    if (url.protocol !== "https:") throw new Error("expected an HTTPS URL");
    const response = await fetch(url, { method: "HEAD", signal: AbortSignal.timeout(20_000) });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
  } catch (error) {
    issues.push(`${entry.id}: standalone target ${entry.standalone}: ${error.message}`);
  }
}
const quickstartChecks = Object.values(portfolios).flat().flatMap((entry) => {
  if (entry.workbench) return [];
  const guide = quickstarts[entry.id];
  if (!Object.hasOwn(quickstarts, entry.id) || !Array.isArray(guide)) {
    issues.push(`${entry.id}: missing source quickstart`);
    return [];
  }
  const [example, instructions, expectedResult, license = "LICENSE", directory = false] = guide;
  const requiredText = { example, instructions, expectedResult, license };
  const invalidFields = Object.entries(requiredText)
    .filter(([, value]) => typeof value !== "string" || !value.trim())
    .map(([field]) => field);
  if (typeof directory !== "boolean") invalidFields.push("directory");
  if (invalidFields.length) {
    issues.push(`${entry.id}: invalid source quickstart fields: ${invalidFields.join(", ")}`);
    return [];
  }
  const fileBase = entry.source.replace("/tree/", "/blob/");
  return [
    [`${fileBase}/README.md`, false],
    [`${directory ? entry.source : fileBase}/${example}`, directory],
    [`${fileBase}/${license}`, false],
  ].map(([url, isDirectory]) => ({ id: entry.id, url, isDirectory }));
});
for (let offset = 0; offset < quickstartChecks.length; offset += 10) {
  await Promise.all(quickstartChecks.slice(offset, offset + 10).map(async ({ id, url, isDirectory }) => {
    try {
      await checkGitHubTarget(new URL(url), isDirectory);
    } catch (error) {
      issues.push(`${id}: quickstart target ${url}: ${error.message}`);
    }
  }));
}
const buildGuides = Object.values(portfolios).flat().filter(entry => Object.hasOwn(entry, "build"));
for (let offset = 0; offset < buildGuides.length; offset += 10) {
  await Promise.all(buildGuides.slice(offset, offset + 10).map(async (entry) => {
    try {
      const target = new URL(entry.build);
      if (target.origin === "https://github.com") {
        await checkGitHubTarget(target, false);
      } else {
        if (target.protocol !== "https:" || !entry.workbench ||
            target.origin !== new URL(entry.workbench).origin) {
          throw new Error("expected a GitHub file or a guide on the workbench's HTTPS origin");
        }
        const response = await fetch(target, { method: "HEAD", signal: AbortSignal.timeout(20_000) });
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
      }
    } catch (error) {
      issues.push(`${entry.id}: build guide ${entry.build}: ${error.message}`);
    }
  }));
}
const browserEntries = Object.values(portfolios).flat().filter(entry => entry.workbench);
for (let offset = 0; offset < browserEntries.length; offset += 10) {
  await Promise.all(browserEntries.slice(offset, offset + 10).map(async (entry) => {
    try {
      const url = new URL(entry.receipt);
      if (url.protocol !== "https:" || url.origin !== new URL(entry.workbench).origin ||
          !url.pathname.endsWith(".json")) {
        throw new Error("expected a JSON receipt on the workbench's HTTPS origin");
      }
      const response = await fetch(url, { signal: AbortSignal.timeout(20_000) });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const receipt = await response.json();
      if (typeof receipt?.schema !== "string" || !receipt.schema.trim()) {
        throw new Error("missing release receipt schema");
      }
    } catch (error) {
      issues.push(`${entry.id}: release receipt ${entry.receipt ?? "(missing)"}: ${error.message}`);
    }
  }));
}
if (issues.length) {
  console.error(issues.join("\n"));
  process.exitCode = 1;
} else {
  console.log(`Launcher matches all ${Object.keys(owners).length} project host catalogs, ${quickstartChecks.length} quickstart targets, ${buildGuides.length} build guides, and ${browserEntries.length} release receipts.`);
}
