import { portfolios } from "./catalog.mjs";

const selector = document.querySelector("#project");
const application = document.querySelector("#application");
const status = document.querySelector("#status");
const standalone = document.querySelector("#standalone");
const source = document.querySelector("#source");
const build = document.querySelector("#build");
const nav = document.querySelector("[aria-label=Portfolios]");
let currentPortfolio;
let currentProject;
let loadingTimeout;

function render() {
  const query = new URLSearchParams(location.search);
  const requested = query.get("portfolio");
  currentPortfolio = Object.hasOwn(portfolios, requested) ? requested : "network";
  const projects = portfolios[currentPortfolio];
  const project = projects.find(item => item.id === query.get("project")) || projects[0];
  currentProject = project.id;
  selector.replaceChildren(...projects.map(item =>
    new Option(item.id + " · " + item.label, item.id, false, item.id === currentProject)
  ));
  nav.replaceChildren(...Object.keys(portfolios).map(portfolio => {
    const link = document.createElement("a");
    link.href = "?" + new URLSearchParams({ portfolio });
    link.textContent = portfolio.toUpperCase();
    if (portfolio === currentPortfolio) link.setAttribute("aria-current", "page");
    return link;
  }));

  source.href = project.source;
  build.hidden = !project.build;
  if (project.build) build.href = project.build;
  standalone.hidden = !project.workbench;
  if (!project.workbench) {
    status.textContent = project.id + " has project documentation and source available.";
    return;
  }
  standalone.href = project.workbench;
  application.title = project.id + " · " + project.label;
  status.textContent = "Opening " + project.id + "…";
  loadingTimeout = setTimeout(() => {
    status.textContent = "Still loading. You can also open the standalone workbench.";
  }, 10000);
  application.hidden = false;
  // Replace the first iframe entry so Back returns to the previous project.
  application.contentWindow.location.replace(project.workbench);
}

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
  clearTimeout(loadingTimeout);
  status.textContent = "";
});
render();
