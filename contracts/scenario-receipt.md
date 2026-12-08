# NETWORK scenario receipt v1

Use one receipt per scenario comparison. Keep the original tool's output and pin its revision alongside the receipt.

| Section | Required content |
| --- | --- |
| Identity | Receipt version, project ID, scenario ID, producing command and exact code revision. |
| Inputs | Source, version or retrieval date, content hash or immutable reference, and measurement basis. State what was assumed. |
| Network | Study boundary, entities and connections, time horizon, demand or service, capacities and constraints. |
| Comparison | Baseline, candidate intervention, and which inputs or rules changed. Identify baseline and intervention on the same scope or explain the limits of comparison. |
| Outcomes | Metric, value or explicit unavailable status, unit, denominator where relevant, geography, time basis, and whether measured or modeled. |
| Validation | Reproduction command, expected result or tolerance, relevant failure cases, uncertainty and scenario limits. |
| Evidence access | Distribution scope, input licensing and attribution, and location of the underlying output. |

Use a project’s own meanings and units. In a ROUTE receipt, delay may be reported per modeled trip. In a GAUGE receipt, service frequency may be reported per corridor per day. The shared record carries both metrics without combining them.

Record explicit unknowns and attach a follow-up to each material gap. An incomplete receipt can support investigation. It needs the missing evidence before it can substantiate a decision.
