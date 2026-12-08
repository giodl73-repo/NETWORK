# Corpus Schema

Each corpus entry is a markdown file with YAML-like frontmatter and dimension
blocks. Stable identity is mandatory: `id` is the join key, while labels, map
names, voltage class, and ISO zones are presentation or grouping fields.

## Frontmatter

```yaml
---
id: line:palo-verde-devers-500kv
type: line
termini: [palo-verde, devers]
states: [AZ, CA]
tier: T1
sla: transfer-critical
---
```

Required keys:

| Key | Rule |
|---|---|
| `id` | Stable bus, line, or interface id. Missing ids reject the entry. |
| `type` | Element class such as `bus`, `line`, or `interface`. |

Optional keys:

| Key | Rule |
|---|---|
| `termini` | Stable endpoint ids for lines or interfaces. |
| `states` | Jurisdiction labels; not identity keys. |
| `tier` | T1-T4 classification, populated by WP-004. |
| `sla` | Declared SLA basis, populated by WP-004. |

## Quantity lines

Quantity lines use the body form:

```text
quantity: 1200 | MW | source-needed | -
```

Columns are `value | unit | evidence-label | source-id`. A quantity with no
`source-id` and no `evidence-label` is held, not promoted. Supported labels are:
`implemented`, `heuristic`, `simulated`, `proxy`, `planned`, `held`,
`source-needed`, and `confidence-limited`.
