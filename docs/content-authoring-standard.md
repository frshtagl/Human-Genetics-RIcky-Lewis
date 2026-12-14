# Content Authoring and Scientific Quality Standard

## Purpose

Keep the Human Genetics Reader deep, accurate, readable and consistent as the library grows. The objective is not maximum word count; it is maximum useful understanding per section.

## Required teaching sequence

For each major concept, answer in this order where appropriate:

1. **Definition:** What exactly is the term?
2. **Mechanism:** What happens at the molecular or cellular level?
3. **Causal chain:** How does the mechanism produce the observed phenotype or data?
4. **Context:** When does this model apply, and what are its exceptions?
5. **Application:** How is it used in diagnosis, laboratory work, research or risk calculation?
6. **Interpretation:** What can and cannot be concluded from the evidence?
7. **Recall:** What must a learner be able to explain, calculate or distinguish?

## Depth layers

Every full chapter should provide several levels without making the main explanation unreadable:

- **Core:** the minimum concept needed to understand the topic.
- **Mechanistic depth:** molecular details, pathways, cell biology and causal logic.
- **Clinical/research application:** real genes, disorders, tests, datasets or study designs.
- **Advanced nuance:** exceptions, limitations, contested evidence and common analytical pitfalls.
- **Exam focus:** concise facts, comparisons, calculations and common traps.

## Evidence and source hierarchy

Use sources according to the claim being made:

1. Current professional consensus guidelines and curated expert frameworks for clinical interpretation (for example ACMG/AMP, ClinGen, CPIC and relevant specialty societies).
2. GeneReviews and authoritative clinical resources for disease-specific mechanisms, inheritance, testing and counselling.
3. NCBI Bookshelf, NHGRI, MedlinePlus Genetics, CDC and high-quality university resources for foundational teaching.
4. Primary research and systematic reviews for emerging findings, novel mechanisms and performance claims.
5. Curated databases (ClinVar, gnomAD, Ensembl, RefSeq, MANE, OMIM, DECIPHER, Orphanet, PGS Catalog) for the specific data they host.

A database entry is evidence to inspect, not an automatic truth label. Record review status, submitter, date, reference build, transcript and phenotype context when those details matter.

## Scientific writing rules

- Use current gene symbols and distinguish gene symbols from protein names.
- Italicize gene symbols in prose where formatting permits; use protein symbols in roman type.
- Distinguish a DNA variant from its RNA and protein consequence.
- Use HGVS-style variant descriptions only when the reference accession/version and transcript are known.
- Distinguish pathogenicity from clinical significance in a particular patient.
- Distinguish association from causation.
- Distinguish penetrance from expressivity, heritability from individual determinism, and linkage from linkage disequilibrium.
- Avoid saying that all variants are mutations or that all mutations are harmful.
- Avoid treating a negative result as proof of no genetic cause.
- State the population, denominator, age range, assay and assumptions behind numerical risks.
- Avoid universal recurrence percentages for de novo conditions or mosaicism.
- Explain that short-read exome/genome sequencing has technical blind spots; do not claim that one test detects everything.
- Include disease-specific caveats when a textbook rule has important exceptions.

## Chapter structure

Use plain UTF-8 text files in content/ so they can be compiled into the offline app without a web runtime.

Apply one consistent hierarchy across all chapters:

- The app header supplies the chapter title; do not repeat the app masthead inside the reading body.
- Parts group major themes.
- Main sections use chapter-based numbering (for example, 2.4 or 4.12).
- Subsections use a third numbering level (for example, 2.4.1 or 3.6.2).
- Short internal labels such as CLINICAL EXAMPLE, IMPORTANT DISTINCTION and EXAM TRAP are subordinate headings, not new main sections.
- Keep the original textbook's chapter map and section order where the material is source-aligned.
- Numbering must be unique within a chapter and must not be applied to ordinary question or list items.

Do not create a heading for every paragraph. Add a subsection only when it marks a genuine change of concept, mechanism, process stage or application. Keep each paragraph focused on one idea. Consolidate repeated explanations while retaining short revision summaries when they serve a distinct learning purpose.

The native reader interprets these plain-text heading conventions and renders parts, sections, subsections, paragraphs and lists with distinct typography. Do not make the app depend on a web or Markdown runtime.

Recommended chapter content sections:

- CHAPTER SNAPSHOT
- LEARNING OBJECTIVES
- CORE CONCEPTS
- MECHANISM / PATHWAY
- CLINICAL OR RESEARCH APPLICATION
- HOW TO INTERPRET / CALCULATE
- COMPARISON TABLES
- HIGH-YIELD FACTS
- COMMON EXAM TRAPS
- WORKED PROBLEMS
- CASE-BASED REASONING
- ACTIVE RECALL
- MCQ SELF-TEST
- ANSWER KEY WITH EXPLANATIONS
- GLOSSARY
- SELECTED REFERENCES
- EDITORIAL / LIMITATION NOTE

A short module may omit sections that genuinely do not apply. Do not add filler just to satisfy a template.

## Question-writing standard

- Build most assessment items at Bloom C2 (understand) or C3 (apply); pure C1 recall should be exceptional and should not dominate a chapter bank.
- C2 stems should require explanation, comparison, interpretation or recognition of a mechanism in context rather than merely naming a definition.
- C3 stems should require learners to apply a rule or mechanism to a short clinical, laboratory, sequence, pedigree, population or research scenario.
- Use four plausible, mutually distinct options and one unambiguously best answer. Distractors should represent specific, teachable misconceptions; avoid joke options, overlapping choices, hidden assumptions and grammatical clues.
- Make the stem self-contained. State relevant population, assay, reference, inheritance model, denominator, age or experimental conditions whenever they affect the answer.
- Avoid trick wording that tests reading speed rather than genetics. A difficult item should be difficult because the reasoning is meaningful.
- Explain why the correct answer is correct and why the most tempting alternatives fail. For calculations, show the working and state the assumptions.
- Map each question to a primary learning outcome and Basic/Intermediate/Advanced difficulty in `docs/mcq-audit/MCQ_LEARNING_OUTCOME_MAP.csv`; record its C2/C3 cognitive level in `docs/mcq-audit/MCQ_COGNITIVE_LEVEL_MAP.csv`.
- Balance correct-answer positions across A–D; do not create predictable answer-letter cycles.
- Review scientific correctness, option quality, ambiguity, duplication, answer-key agreement and learning-outcome coverage before calling a chapter complete.
- Preserve existing short-answer practice when adding an MCQ section to a chapter; the two assessment formats serve different purposes.
- Never use an MCQ as a substitute for explaining the underlying concept.

## Reference maintenance

Each chapter must list source title, organization/authors, year or last update where available, and a stable URL. For fast-changing standards, state the version/date consulted. Recheck clinical guidance and database interfaces before making current claims.

## Copyright and privacy

Write original explanations and examples. Do not copy textbook passages, figures, tables or extracted page text into the public repository. Keep user-owned PDFs, page images, extracted text and local book packages on the user's device. Public source references and original summaries are acceptable.

## Review checklist before merging

- [ ] Every chapter has a clear section and subsection hierarchy.
- [ ] Numbering agrees with the chapter map and contains no duplicate or skipped sections.
- [ ] Definitions, mechanisms, examples, calculations and answer keys agree with one another.
- [ ] Repeated explanations have been consolidated without deleting useful revision summaries.
- [ ] Clinical and population-level claims are appropriately qualified.
- [ ] Current references support the claims for which they are cited.
- [ ] The Android reader displays headings, paragraphs and lists distinctly at small and large font sizes.

- [ ] No unsupported or fabricated factual claims.
- [ ] Mechanisms are biologically coherent and appropriately qualified.
- [ ] All probabilities state their assumptions and denominator.
- [ ] Clinical examples are checked against authoritative disease-specific sources.
- [ ] Test limitations are explicit.
- [ ] VUS, penetrance, expressivity and risk are not conflated.
- [ ] References are relevant and traceable.
- [ ] Questions and answer key agree.
- [ ] Chapter is readable on a phone without images.
- [ ] Searchable headings and stable terminology are present.
- [ ] No private textbook material or personal data has been committed.


## High-yield visual mindmaps

- Provide at least one chapter-level mindmap for every built-in chapter; add a second map only when it separates a genuinely different mechanism or problem-solving task.
- Keep the root concept clear and organise the map into a small number of meaningful branches.
- Prefer short, exam-relevant nodes: definitions, causal steps, key comparisons, calculations, exceptions and interpretation traps.
- Use hierarchy to show relationships; do not turn the map into a miniature chapter or duplicate paragraphs.
- Preserve scientific qualifications. Association is not causation, a variant is not a diagnosis, and a pedigree pattern is not molecular confirmation.
- Render maps to local SVG assets so they work offline. The app should let learners open a map in a dedicated viewer, pan across it and zoom without internet access.
- Keep every map source in `assets/mindmaps/src/`; generated SVGs belong in `assets/mindmaps/rendered/`. CI must render and validate every source before packaging.

## Mobile-first comparison tables

Use native two-column text tables when the learner must compare categories, mechanisms, laboratory methods, stages or clinical consequences. Keep the first column short and the second column explanatory. Avoid wide multi-column tables, pasted spreadsheet layouts and image-only tables. A table should resolve a real comparison; do not add one merely for decoration. Each table must be understandable without color and remain legible at the smallest supported phone width.


## Expanded revision and mindmap standard

- Maintain exactly 60 distinct, non-duplicative One-liners for each of the thirteen built-in chapters. CI must reject missing/extra entries and duplicate statements within a chapter.
- Each One-liner must state one mechanism, inheritance rule, quantitative relationship, diagnostic limitation or common reasoning trap; preserve assumptions and uncertainty.
- Balance each chapter across core definitions, molecular or cellular mechanisms, inheritance and probability, clinical correlations, laboratory interpretation, key comparisons and common exam traps.
- Write one self-contained, scientifically qualified sentence per entry; avoid vague fragments, repeated definitions, unsupported absolutes and facts that are not examinable.
- Use exact chapter titles, distinct topic labels and consistent terminology; state the conditions behind ratios, risks, test performance and population estimates.
- Every chapter must have at least one PlantUML mindmap. Add focused maps only when a dense subtopic has a distinct conceptual structure not already clear in the overview map.
- Keep maps to roughly 4–5 first-level branches and no more than three node levels. Use concise labels rather than paragraph text.
- Every map must open in a dedicated full-screen image viewer with zoom controls and scroll/swipe/drag panning. The viewer and all SVG assets must remain available offline.
- Scientific claims added to chapters or maps must be traceable to a named authoritative source in docs/research-sources.md; distinguish peer-reviewed work from preprints and state population or assay limits.
