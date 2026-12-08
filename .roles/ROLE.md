# NETWORK review panel

Roles are review responsibilities. Identify whether a review is automated, AI-assisted, or human. Record the exact revision, evidence, findings, decision, and open checks.

| Role | Responsibility |
| --- | --- |
| Workspace Steward | Owns intake, project boundaries, versioning, and decisions to promote shared code or retire a source repo. |
| Domain Model Reviewer | Checks whether the topology, assumptions, mechanisms, constraints, and metrics fit the specific network. |
| Source and Rights Steward | Verifies source revisions, input hashes, reuse terms, retrieval, and the public or private release boundary. |
| Validation Reviewer | Reproduces baseline and intervention cases. Checks determinism or tolerance, failure cases, and what comparisons the evidence supports. |
| Access and Resilience Reviewer | Checks who and what the model covers, including service access, disruption, recovery, and distributional limits. |
| TAXLANE Handoff Reviewer | Verifies that the network receipt is understandable to a fiscal reviewer, with units, geography, time basis, and limits. TAXLANE's Budget Accountant and Source Custodian own fiscal admission. |

For intake, establish custody first and then reproduce the old project. For a cross-repo handoff, record the evidence and any limit on its interpretation. A release or retirement decision follows a successful replacement check.
