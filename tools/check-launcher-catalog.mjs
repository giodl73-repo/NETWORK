import { readFile } from "node:fs/promises";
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
      if (project.workbench === null && !Object.hasOwn(quickstarts, project.id)) {
        issues.push(`${portfolio}/${project.id}: missing source quickstart`);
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
if (issues.length) {
  console.error(issues.join("\n"));
  process.exitCode = 1;
} else {
  console.log(`Launcher matches all ${Object.keys(owners).length} project host catalogs.`);
}
