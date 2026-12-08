const portfolios = {
  network: {
    ROUTE: "Freight corridors",
    GAUGE: "Passenger rail frequency",
    HARBOR: "Ports",
    TARMAC: "Aviation",
    PACKET: "Communications",
    PYLON: "Electricity",
    BASIN: "Water supply",
    DRAIN: "Drainage",
  },
  taxlane: {
    TAXLANE: "Budget explorer",
    ANCHOR: "Social Security",
    LIFELINE: "SNAP and household resources",
    COVENANT: "Veterans benefit obligations",
    BASTION: "Defense",
    ENVOY: "Foreign assistance",
    TRIBUNAL: "Federal court caseflow",
  },
};

const selector = document.querySelector("#project");
const application = document.querySelector("#application");
const status = document.querySelector("#status");
const standalone = document.querySelector("#standalone");
const source = document.querySelector("#source");
const tabs = Array.from(document.querySelectorAll("[data-portfolio]"));
const site = "https://giodl73-repo.github.io";
const github = "https://github.com/giodl73-repo";
let currentPortfolio;
let currentProject;
let loadingTimeout;

function render() {
  const query = new URLSearchParams(location.search);
  const requested = query.get("portfolio");
  currentPortfolio = Object.hasOwn(portfolios, requested) ? requested : "network";
  const projects = portfolios[currentPortfolio];
  const chosen = query.get("project");
  const project = Object.hasOwn(projects, chosen) ? chosen : Object.keys(projects)[0];
  currentProject = project;
  selector.replaceChildren(...Object.entries(projects).map(([id, label]) =>
    new Option(id + " · " + label, id, false, id === project)
  ));
  for (const tab of tabs) {
    if (tab.dataset.portfolio === currentPortfolio) {
      tab.setAttribute("aria-current", "page");
    } else {
      tab.removeAttribute("aria-current");
    }
  }

  const destination = site + "/" + project + "/";
  const umbrella = currentPortfolio.toUpperCase();
  standalone.href = destination;
  source.href = project === umbrella
    ? github + "/" + umbrella
    : github + "/" + umbrella + "/tree/main/projects/" + project.toLowerCase();
  application.title = project + " · " + projects[project];
  status.textContent = "Opening " + project + "…";
  clearTimeout(loadingTimeout);
  loadingTimeout = setTimeout(() => {
    status.textContent = "Still loading. You can also open the standalone workbench.";
  }, 10000);
  application.hidden = false;
  // Replace the initial frame entry so Back returns to the previous project.
  application.contentWindow.location.replace(destination);
}

function navigate(portfolio, project) {
  const query = new URLSearchParams({ portfolio });
  if (project) query.set("project", project);
  location.assign("?" + query);
}

selector.addEventListener("change", () => {
  const project = selector.value;
  selector.value = currentProject;
  navigate(currentPortfolio, project);
});
application.addEventListener("load", () => {
  for (const link of application.contentDocument?.links ?? []) {
    if (link.origin === location.origin && link.pathname === location.pathname) {
      link.target = "_top";
    }
  }
  clearTimeout(loadingTimeout);
  status.textContent = "";
});
render();
