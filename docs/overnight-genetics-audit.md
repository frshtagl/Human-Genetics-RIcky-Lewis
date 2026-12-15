# Overnight genetics app audit

Review branch: `agent/overnight-genetics-audit`. Baseline: [b23e482](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/commit/b23e4829250b783ff2f9873a3f4c7179e9801dbf), the Chapter 13 review branch tip built from `genetics-depth-foundation`. Nothing here is merged or released.

## How to review or undo

Each batch has a separate commit and a numbered record below. Use the commit diff to see exactly what changed. Check hosted workflows against that commit's SHA, not against a previous run. To undo a batch on this review branch, use `git revert <batch-commit-sha>` and resolve any overlap with newer edits; do not reset or force-push a shared branch. To abandon the whole experiment, leave this branch unmerged. The baseline commit remains available for comparison.

Mark every source, check, caveat and unresolved claim in this log. For content, prefer authoritative guidance, original research or accessible reference texts; cite the specific claim instead of using a general source dump. Preserve assessment IDs and meaning unless deliberately updating their maps; distinguish a passed build from hands-on UI testing.

## Batch 01 — Prenatal screening: sample origin and interpretation

- **Chapter 3, §3.7.4, method table and glossary.** Replaced wording that could suggest most plasma cfDNA is placental with an explicit distinction between the mixed sample and the pregnancy-associated fraction. Defined “fetal fraction” and kept Chapter 3 as the home of no-call and screening interpretation.
- **Chapter 13, §13.2.2 and glossary.** Aligned the terminology with Chapter 3, linked the reader back to the fuller explanation, and removed an incorrect year from the ACMG/CAP technical standard citation.
- **Chapter 13, Q5.** Replaced a near-duplicate of Chapter 3 Q14 with an applied discordance question. Confined placental mosaicism is a possible explanation, not established by a high-risk screen and a negative result in the sampled amniotic cells. The existing question ID, answer letter C, and general prenatal-screening learning-outcome mapping are retained.
- **Evidence:** [SMFM Consult Series #74](https://publications.smfm.org/publications/620-society-for-maternal-fetal-medicine-consult-series-74cell/) for the screening/diagnostic distinction and [full guidance](https://doi.org/10.1002/pmf2.70139) for causes of discordance; [ACMG/CAP technical standard, fetal fraction section](https://pmc.ncbi.nlm.nih.gov/articles/PMC13772124/) for sample composition and the fetal-fraction definition.
- **Checks:** `git diff --check`; targeted comparison of Chapter 3 and 13 answer-key sequences and counts plus all four options for Chapter 13 Q5; `bash scripts/render-mindmaps.sh`; `python3 scripts/validate-study-assets.py` (226 mapped questions, 780 unique chapter one-liners, 26 mindmaps); `python3 scripts/validate-release-contract.py`. No UI change; native app not launched in this batch.
- **Baseline CI, not proof for this patch:** [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49599398768) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49599398683) passed on `b23e482`. Check this batch separately.

## Next review passes

These are candidates, not findings. Prefer one coherent patch per pass. Record why a reviewed section did not need a change instead of adding content for its own sake.

1. Chapters 4–5: audit pedigree risk, conditional probabilities, penetrance assumptions and linkage practice against worked answers and learning-outcome maps.
2. Chapters 9–12: audit conceptual accuracy and repeated material across replication, gene expression and mutation/repair; prioritize errors that affect exam answers.
3. Chapters 1–2 or 6–8: review one additional topic and its draft questions for claims, uncertainty, and redundant or obvious distractors.
4. Study UI: inspect quiz feedback, keyboard focus, and narrow-screen handling. Make changes only when an issue is reproducible and the native entry point can be exercised. Don't change styling for its own sake.
5. Final: verify the branch HEAD and exact-SHA workflows, summarize completed and deferred work, and report the compare link and rollback guidance.
