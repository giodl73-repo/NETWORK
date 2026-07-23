## Summary

Describe the change and the PYLON surface it affects.

## Claim Boundary

- [ ] Evidence labels, scale labels, and source custody are preserved.
- [ ] No model-of-record, stability, interconnection approval, reliability compliance, procurement, project-selection, endorsement, ROI, or validation claim is introduced unless explicitly source-backed and reviewed.
- [ ] Any changed public claim has a traceable source path or is marked held/source-needed/confidence-limited.

## Validation

```powershell
git diff --check -- README.md CONTRIBUTING.md docs .github
```
