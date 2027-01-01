import { portfolios } from "./catalog.mjs";
import { quickstarts } from "./quickstarts.mjs";

const selector = document.querySelector("#project");
const application = document.querySelector("#application");
const status = document.querySelector("#status");
const standalone = document.querySelector("#standalone");
const source = document.querySelector("#source");
const build = document.querySelector("#build");
const releaseReceipt = document.querySelector("#release-receipt");
const guides = document.querySelector("#guides");
const journey = document.querySelector("#journey");
const portfolioSelector = document.querySelector("#portfolio");
let currentPortfolio;
let currentProject;
let activeWorkbench;
let loadingTimeout;

function render() {
  const query = new URLSearchParams(location.search);
  const requested = query.get("portfolio");
  currentPortfolio = Object.hasOwn(portfolios, requested) ? requested : "network";
  const projects = portfolios[currentPortfolio];
  const project = projects.find(item => item.id === query.get("project")) || projects[0];
  currentProject = project.id;
  activeWorkbench = project;
  portfolioSelector.replaceChildren(...Object.keys(portfolios).map(name =>
    new Option(name === "mdview" ? "MDKIT" : name.toUpperCase(), name, false, name === currentPortfolio)
  ));
  selector.replaceChildren();
  for (const [label, isBrowser] of [["Workbenches", true], ["Source only", false]]) {
    const entries = projects.filter(item => Boolean(item.workbench) === isBrowser);
    if (!entries.length) continue;
    const group = document.createElement("optgroup");
    group.label = label;
    group.append(...entries.map(item =>
      new Option(item.id + " · " + item.label, item.id, false, item.id === currentProject)
    ));
    selector.append(group);
  }

  source.href = project.source;
  journey.href = "journeys.html#" + currentPortfolio;
  build.hidden = !project.workbench;
  releaseReceipt.hidden = !project.receipt;
  if (project.receipt) releaseReceipt.href = project.receipt;
  else releaseReceipt.removeAttribute("href");
  if (!build.hidden) {
    build.href = project.build ?? project.source + "#readme";
    build.textContent = project.build ? "Build guide" : "Project guide";
  }
  guides.hidden = false;
  journey.hidden = false;
  // An archived source can link to its successor without embedding it as a workbench.
  const destination = project.workbench ?? project.standalone;
  standalone.hidden = !destination;
  if (destination) standalone.href = destination;
  else standalone.removeAttribute("href");
  if (!project.workbench) {
    const guide = quickstarts[project.id];
    if (guide) {
      const [example, input, output, license = "LICENSE", directory = false] = guide;
      const fileBase = project.source.replace("/tree/", "/blob/");
      document.querySelector("#quickstart-title").textContent = project.id + " quickstart";
      document.querySelector("#quickstart-input").textContent = input;
      document.querySelector("#quickstart-output").textContent = "Expected result: " + output;
      document.querySelector("#quickstart-readme").href = fileBase + "/README.md";
      document.querySelector("#quickstart-example").href = (directory ? project.source : fileBase) + "/" + example;
      document.querySelector("#quickstart-license").href = fileBase + "/" + license;
      document.querySelector("#quickstart").hidden = false;
    } else {
      status.textContent = project.id + " has project documentation and source available.";
    }
    return;
  }
  application.title = project.id + " · " + project.label;
  status.textContent = "Opening " + project.id + "…";
  loadingTimeout = setTimeout(() => {
    status.textContent = "Still loading. You can also open the standalone workbench.";
  }, 10000);
  application.hidden = false;
  // Replace the first iframe entry so Back returns to the previous project.
  application.contentWindow.location.replace(project.workbench);
}

portfolioSelector.addEventListener("change", () => {
  const portfolio = portfolioSelector.value;
  portfolioSelector.value = currentPortfolio;
  location.assign("?" + new URLSearchParams({ portfolio }));
});
selector.addEventListener("change", () => {
  const project = selector.value;
  selector.value = currentProject;
  location.assign("?" + new URLSearchParams({ portfolio: currentPortfolio, project }));
});
application.addEventListener("load", () => {
  if (application.hidden) return;
  for (const link of application.contentDocument?.links ?? []) {
    if (link.origin === location.origin && link.pathname === location.pathname) {
      link.target = "_top";
    }
  }
  if (activeWorkbench?.engineStatus) {
    if (!status.dataset.engine) status.textContent = "Starting " + currentProject + "\u2026";
    return;
  }
  clearTimeout(loadingTimeout);
  status.textContent = "";
});
window.addEventListener("message", event => {
  if (!activeWorkbench?.engineStatus ||
      event.source !== application.contentWindow ||
      event.origin !== new URL(activeWorkbench.workbench).origin ||
      event.data?.type !== "portfolio.workbench.status.v1" ||
      event.data.project !== currentProject) return;
  const messages = {
    ready: currentProject + " is ready.",
    error: currentProject + " could not start. Retry in the workbench or open it standalone.",
  };
  if (!Object.hasOwn(messages, event.data.state)) return;
  clearTimeout(loadingTimeout);
  status.dataset.engine = event.data.state;
  status.textContent = messages[event.data.state];
});
render();
