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

- **Batch 01 exact-commit CI:** On `1d51b6b`, [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49601120200) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49601120160) both passed. This is build/test evidence, not hands-on app testing.

## Batch 02 — Conditional carrier risk and testcross sampling

- **Chapter 4, conditional probability and Q19.** Added a short natural-frequency example: one carrier remains among 101 negative screens under the explicit fictional assumptions. Reworked the repetitive Q19 so the learner applies a residual carrier probability rather than redoing the existing `1/120` problem. Correct answer remains C: `(2/3) × (1/101) × (1/4) = 1/606`. The clinical inputs are illustrative, not patient or population estimates. [ACMG carrier-screening practice resource](https://pmc.ncbi.nlm.nih.gov/articles/PMC8488021/) supports the negative-screen limitation; the worked denominator follows conditional probability.
- **Chapter 5, recombination limits, linkage checklist, revision point 23 and Q18.** Clarified that the standard 50% bound is on the underlying probability, not every observed proportion. For example, 11 recombinants out of 20 can arise by sampling at a true 50%; the result cannot be read as 55 cM or proof of separate chromosomes. Answer C still applies. [Martin and Hospital, Genetics (2006)](https://pmc.ncbi.nlm.nih.gov/articles/PMC1461428/) distinguishes expected recombination fraction from an estimate; the simple sample calculation does not depend on the paper's inbred-line design.
- **Assessment trace.** Updated only the assessed-topic text for `C04-Q19` and `C05-Q18`; retained both learning outcomes, difficulty labels, cognitive levels, answer keys, and total question count.
- **Checks:** clean `git diff --check`; exact arithmetic, 40 unchanged answer keys, four options in each edited item, exactly two altered topic mappings, and all 226 mapping IDs unchanged. Ran the pinned PlantUML renderer, `python3 scripts/validate-study-assets.py` and `python3 scripts/validate-release-contract.py`. No UI changes or hands-on app test.
- **Carry forward:** Inspect the exact-commit CI runs. Chapter 13 Q5 now differs from Chapter 3 Q14, but still overlaps with Chapter 3 Q15 on placental mosaicism; a distinct worked predictive-value question is a candidate for a later pass after source and mapping review.

- **Batch 02 exact-commit CI:** On `dfa9a2b`, [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49609127888) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49609127946) passed. This was not hands-on app testing.

## Batch 03 — Distinct questions on splicing and mobile DNA

- **Chapter 12 Q9:** Replaced a second exon-length exercise with an RNA-junction interpretation item. The 4–6 junction shows exon 5 was skipped in those molecules, not that all RNA is altered or that the variant is pathogenic. Chapter 11 Q11 and Chapter 12 Q10 retain the frame exercises. [ClinGen SVI splicing recommendations](https://pubmed.ncbi.nlm.nih.gov/37352859/) support distinguishing observed RNA effects from clinical classification.
- **Chapter 12, pseudogenes teaching note and Q12:** Instead of repeating Chapter 11 Q15 on Alu machinery, the learner now distinguishes an RNA-derived retrocopy from whole-gene DNA duplication using multiple sequence clues. [Esnault et al., Nature Genetics (2000)](https://pubmed.ncbi.nlm.nih.gov/10742098/) experimentally demonstrated LINE-mediated generation of copies displaying intron loss and a poly(A) tract. The clues do not determine whether a particular copy functions.
- **Assessment trace:** Updated the assessed topics for `C12-Q09` and `C12-Q12`; same learning-outcome IDs, cognitive levels, difficulties and answer letters (B and B). No change to Chapter 11.
- **Checks:** Clean `git diff --check`; verified that all Chapter 12 answer letters, counts and identifiers are unchanged, both changed items still have four distinct choices, and only their two topic labels changed. The pinned PlantUML renderer, study-asset checks and release-contract checks passed. No UI change or hands-on testing; check this commit's exact CI separately.

- **Batch 03 exact-commit CI:** On `35f5fb1`, [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49621631565) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49621631567) passed. This did not exercise the app by hand.

## Batch 04 — DNA repair: separate mechanism from clinical interpretation

- **Chapter 9 §9.5.2–4:** Kept the lesion-to-pathway reference table and checkpoint explanation because they serve the chapter’s fork and fidelity focus. In §9.5.4 replaced the repeated Lynch association with a cross-reference to Chapter 12; kept the Fanconi and BRCA pathway examples.
- **Chapter 12 §12.7.5:** Made the XP versus XP-V distinction explicit and linked back to Chapter 9 for the bypass mechanism. [GeneReviews: Xeroderma Pigmentosum](https://www.ncbi.nlm.nih.gov/books/NBK1397/) confirms intact NER and altered POLH in XP-V.
- **Chapter 12 §12.7.5:** Clarified that MSI-H in a colorectal tumour is not itself a Lynch diagnosis. Explained why acquired MLH1 methylation can produce the same result in a sporadic tumour, and why an inherited EPCAM deletion is relevant to MSH2. [GeneReviews: Lynch Syndrome, Diagnosis](https://www.ncbi.nlm.nih.gov/books/NBK1211/#hnpcc.Diagnosis) and [tumour interpretation table](https://www.ncbi.nlm.nih.gov/books/NBK1211/table/hnpcc.T.tumor_tissue_test_results_interp/) support these distinctions. No diagnostic thresholds or patient recommendations were added.
- **Checks:** `git diff --check`; targeted check of section headings, cross-references, and unchanged MCQ sections in Chapters 9 and 12; pinned PlantUML renderer, study-asset validator, and release-contract validator. No native UI changes or hands-on testing.

- **Batch 04 exact-commit CI:** [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49634989597) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49634989965) failed on `57d5d5f`. In both runs 48 Rust tests passed and two failed. The Chapter 9 shortcut removed the explicit phrase “Lynch syndrome” that both tests require; the Android job stopped before APK compilation.

## Batch 05 — Restore Chapter 9’s explicit Lynch syndrome signpost

- Retained the cross-chapter split: Chapter 9 §9.5.4 now names Lynch syndrome in its reference to Chapter 12 §12.7.5, where the detailed material lives. The existing Rust tests and release workflows were not changed. No new scientific claim beyond the [GeneReviews evidence cited in Batch 04](https://www.ncbi.nlm.nih.gov/books/NBK1211/).
- **Checks:** `git diff --check`; replayed the Chapter 9 keyword assertions from both failing Rust tests against the failed and corrected source and confirmed the quiz block is unchanged. The pinned PlantUML renderer, study-asset validator and release-contract validator passed. The exact-commit Rust and Android workflows are the end-to-end check; neither substitutes for hands-on UI testing.

- **Batch 05 exact-commit CI:** [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49646146724) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49646146758) both passed on `050ae41`. The two Batch 04 coverage failures are resolved.

## Batch 06 — Heritability does not predict response to instruction

- **Chapter 8 §8.3 and Q6:** Replaced the definition-only recall question, which overlapped with Chapter 7 Q3 and Chapter 1 Q19. The revised fictional example contrasts a heritability estimate for variation in cognitive test scores with a change in the average score after a randomized intervention. It does not assign a numerical gain or imply an updated heritability estimate.
- **Evidence:** [MedlinePlus Genetics](https://medlineplus.gov/genetics/understanding/inheritance/heritability/) for population and environment dependence; [Ritchie and Tucker-Drob (2018)](https://pubmed.ncbi.nlm.nih.gov/29911926/) for the distinction between education–score correlations and estimates of instruction-related effects. The question's hypothetical experiment is not attributed to that meta-analysis.
- **Assessment trace and checks:** `C08-Q06` retains LO03, difficulty, cognitive level and key B. Verified unchanged Chapter 8 headings, question count and answer letters; four options; Chapter 8's existing Rust coverage cues; and only one changed topic mapping. `git diff --check`, pinned PlantUML renderer, study-asset and release-contract checks passed. No UI change or hands-on testing; exact-commit workflows tracked separately.

- **Batch 06 exact-commit CI:** [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49659103360) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49659103374) both passed on `2add2eb`.

## Batch 07 — Chromosomes: calculate positive predictive value

- **Chapter 13 §13.2.2 and Q5:** Chapter 3 retains its CVS/amniocentesis discordance question and explanation of confined placental mosaicism. Chapter 13 now defines positive predictive value and asks for it using counts: 99 true positives and 99 false positives yield 50%. This tests a different skill and separates sensitivity from the probability of an affected pregnancy given a positive screen. The inputs are fictional, not test-performance or patient estimates.
- **Evidence:** [SMFM Consult Series #74, 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC13344640/) explicitly describes the dependence of PPV on prevalence, sensitivity and specificity. The cohort counts and result are a worked example of that relationship, not data from the guidance.
- **Assessment trace and checks:** `C13-Q05` retains LO03, Advanced difficulty, cognitive level and key C. Verified 16 unchanged answer letters, four options, both Rust Chapter 13 topic lists, exact cohort arithmetic and one changed topic mapping. `git diff --check`, pinned PlantUML renderer, study-asset and release-contract checks passed. No change to Chapter 3 or hands-on UI testing.

- **Batch 07 exact-commit CI:** Both [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49669419408) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49669419501) passed on `3d87519`.

## Batch 08 — Distinguish broad- and narrow-sense heritability

- **Chapter 7 §7.3.3 and Q3:** Replaced a duplicate of Chapter 1 Q19 with a variance-component calculation. Chapter 1 keeps the population-level definition, Chapter 7 Q13 keeps the twin-correlation calculation, and Chapter 8 Q6 tests what a change in the mean does and does not imply. The new fictional example uses the same phenotypic-variance denominator in both calculations and changes only the numerator.
- **Evidence:** [Hill, Goddard and Visscher (2008)](https://journals.plos.org/plosgenetics/article?id=10.1371%2Fjournal.pgen.1000008) distinguishes additive and non-additive genetic variance. The question follows the existing chapter formulas; the figures are fictional, not estimates for any human trait.
- **Assessment trace and checks:** `C07-Q03` keeps LO03, difficulty, cognitive level and key D. Verified exact arithmetic, headings, 15 unchanged answer keys, four options, Chapter 7 Rust coverage cues, and one changed topic mapping. `git diff --check`, pinned PlantUML renderer, study-asset and release-contract checks passed. No UI or workflow changes.

- **Batch 08 exact-commit CI:** [Rust checks](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49680334905) and [Android APK Builder](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49680335051) passed on `7bb6b41`, the last commit changing app content. The APK run uploaded a non-expired `Human-Genetics-Android-APK` artifact at the time of this review.

## Native quiz UI handoff — source review only

- Reviewed `QuizOption` and `QuizQuestionCard` in `ui/app-window.slint`, and quiz state and navigation in `src/lib.rs`. The feedback panel explicitly provides correctness, the keyed answer and an explanation. The Rust tests exercise quiz filtering and navigation bounds, not rendered layout or input accessibility.
- Two candidates need device verification: wrapped text inside fixed-height choice rows may not fit at narrow widths; the custom touch controls have no explicit keyboard-focus logic in the choice component. Neither was reproduced on a device. No UI code was changed.
- Test on a native Android device or emulator using the linked Batch 08 APK artifact, plus a desktop build for keyboard behavior. In **Quiz → Chapter 13**, try Q5 and another long-answer question at a narrow viewport and with large text. Confirm that the full choice is visible and tappable, check one correct and one incorrect answer, and verify the explanation, one score increment per submission, back/forward state and reset. On desktop, also check Tab/Shift+Tab, visible focus and Enter/Space; on Android use TalkBack to check labels, selected state and feedback.
- Limits: the connected environment did not provide a native display session, Cargo, or Android device/emulator tooling. Successful build jobs do not establish that these UI interactions work. A failed device check should be captured at its exact build SHA and viewport before any layout or input patch.

## Next review passes

These are candidates, not findings. Prefer one coherent patch per pass. Record why a reviewed section did not need a change instead of adding content for its own sake.

1. Chapters 4–5: first conditional-risk and linkage pass completed in Batch 02. Wider pedigree and penetrance checks remain optional after higher-priority issues.
2. Chapters 9–12: initial quiz and DNA-repair overlap passes completed in Batches 03–04. The overview table and detailed mechanisms serve different purposes; no further deduplication there needed in this pass.
3. Chapter 1 Q19, Chapter 7 Q3/Q13 and Chapter 8 Q6 now test different heritability skills. Batch 08 passed exact-commit CI.
4. Study UI: source review complete. Device and keyboard checks remain open; see the native quiz handoff above.
5. Final: verify the branch HEAD and exact-SHA workflows, summarize completed and deferred work, and report the compare link and rollback guidance.
