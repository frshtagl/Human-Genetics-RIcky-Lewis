# Human Genetics

![Human Genetics launcher icon](assets/human-genetics-icon.png)

Academic attribution shown in the app: Dr. Usman · UHS Lahore (as supplied by the project owner).

An offline-first human genetics study companion and optional original-page reader, built with Rust and Slint for desktop and Android.

The project has three independent content layers:

1. **Built-in high-yield study guide.** Original, expanded explanations for all thirteen built-in chapters are compiled into the application. Chapter 1 is a broad foundation covering DNA chemistry, genome architecture, gene expression, variation, reference genomes, pangenomes, clinical applications, metagenomics and bioethics. Chapter 4 is independently authored single-gene inheritance material; it does not reconstruct an unavailable textbook chapter. Chapters 6–9 cover sex development, complex traits, behavioural genetics, and DNA structure, replication and sequencing. Chapters 10–13 follow the supplied textbook learning outcomes and section sequence, with original explanations and revision material. This layer works without images, PDFs, an account or an internet connection.
2. **Chapter-wise One-liners.** 780 mechanism-rich, exam-focused statements provide exactly 60 revision points for each of the thirteen chapters, covering core concepts, mechanisms, inheritance, clinical correlations, laboratory interpretation, comparisons and common exam traps. A chapter filter keeps revision focused.
3. **Optional private textbook package.** Run the local importer on your own PDFs to add the original page images and extracted page text. This package remains on your device and is not committed to this public repository.

## What is included

- Chapter library for Chapters 1–13, including an original Chapter 4 on single-gene inheritance.
- Expanded text-first study notes for Chapters 1–13, available offline.
- A dedicated, chapter-filtered One-liners tab with 780 high-yield revision points, 60 per chapter.
- An expandable global drawer with seven destinations: Home, One-Liners, Mindmaps, Quiz, Search, Saved and Original Reader; all thirteen chapters also expose expandable section/subsection links.
- A unified teal-and-gold DNA-helix icon across the app masthead, desktop window and Android launcher.
- Chapter 1 includes 12 worked applications, 25 explained MCQs, a glossary and current references on genome assemblies, pangenomes, sequencing, privacy and microbiome research.
- Chapters 4–9 include original mechanisms, clinical/research applications, comparison tables, worked reasoning, active recall, glossaries and explained MCQs; Chapters 6–9 are aligned to the newly supplied source chapters.
- SQLite FTS5 search across study notes and, when installed, imported textbook pages.
- Search results that open the matching study chapter or original page.
- Local bookmarks for study chapters and original pages.
- Original page reader with previous/next navigation when a local package is present.
- Text-only package generation when you do not want page images.
- Android-first Rust + Slint native UI with an expandable global study drawer, chapter/section navigation, persistent light/dark mode, teal/violet/amber palettes, a typography-led study reader and restrained search/bookmark surfaces; no HTML runtime is used by the application.

## Content and copyright

The public repository contains original explanatory study notes, app source code and research references. It does **not** contain the source textbook PDFs, copied textbook chapters, extracted page text or page images. Keep your private .local-book package on your own device.

The built-in notes are a study companion, not a replacement for the original textbook or a clinical reference. Medical decisions should be based on qualified clinical advice.

## Desktop

Install Rust and the system dependencies required by Slint, then run:

~~~~sh
cargo run
~~~~

The app opens in text-first mode if no original-page package is found. By default, it looks for .local-book/ in the current working directory. Set the HGR_BOOK_DIR environment variable to use another package location.

## Import your own textbook pages

Install the importer dependencies:

~~~~sh
python -m pip install pymupdf pillow
~~~~

Copy the front matter and supplied chapter PDFs (Chapters 1–3 and 5–9; eight chapter PDFs plus the front matter) into incoming/ using the filenames shown in book-config.example.json. Chapter 4's built-in study notes are original material and do not require a source PDF; no original Chapter 4 page package is included. Copy the config to book-config.local.json; edit paths only if your filenames differ. Then run:

~~~~sh
python tools/import_pdf.py --config book-config.local.json --output .local-book
~~~~

This creates high-resolution WebP page images, extracted page text, search metadata and section/figure mappings.

### Text-only import

If you want a smaller package without rendered images:

~~~~sh
python -m pip install pymupdf
python tools/import_pdf.py --config book-config.local.json --output .local-book --text-only
~~~~

The app still searches the extracted page text. The built-in high-yield study guide does not depend on this package at all.

## AI-agent and contributor instructions

Before using an AI agent to change this repository, read `EMPIRE_MANIFEST.json` and validate it against `EMPIRE_MANIFEST.schema.json`. The manifest defines the approved project direction, active milestone, branch policy, architecture boundaries, and privacy guardrails. GitHub remains the authority for live branch, pull-request, and CI state.

The active development branch is `genetics-depth-foundation`; the current pull request targets `main`. Do not use the older Android-builder branch unless the user explicitly changes the project direction.

## Android

The Android launcher name is **Human Genetics**. The stable application ID remains `com.frst.humangeneticsreader` so future builds can update the same installation.

The native Android app targets 64-bit ARM devices (\`arm64-v8a\`) running Android 8.0 (API 26) or newer. The built-in genetics study guide is packaged in the APK and works offline. An optional original-page package is read from the app's private \`book-package/\` directory; the app does not yet provide an in-app document picker.

### Build an APK on GitHub (recommended)

The **Android APK Builder** workflow at \`.github/workflows/android-apk.yml\` installs the pinned Java, Rust, Android SDK and NDK toolchains, runs checks and tests, builds the release APK, verifies its ARM64 libraries and signature, then uploads an artifact retained for 30 days.

After this workflow has been merged into the repository's default \`main\` branch, you can request a build whenever you want:

1. Open the repository's **Actions** tab.
2. Select **Android APK Builder**.
3. Select **Run workflow**.
4. Choose the branch to build (for example, \`genetics-depth-foundation\`).
5. Start the workflow and wait for it to complete successfully.
6. Download **Human-Genetics-Android-APK** from the run's **Artifacts** section.
7. Extract the ZIP to get \`human-genetics-arm64.apk\`.

The workflow also runs automatically on pushes to \`main\`, \`agent/**\` and \`genetics-depth-foundation\`, and on pull requests targeting \`main\`. A manual run always uses the branch selected in the Actions form.

By default, each build creates a temporary development signing key on the runner. For repeat test installs that must upgrade in place, you may optionally add the GitHub Actions repository secrets `ANDROID_RELEASE_KEYSTORE_BASE64` and `ANDROID_RELEASE_KEYSTORE_PASSWORD`. Store a base64-encoded, single-key Java keystore and its password in those secrets; use the same password for the keystore and private key. The workflow validates the keystore before building. If both secrets are present, the same development key is reused; if neither is present, an ephemeral key is generated; if only one is present, the build fails rather than silently changing signing identity. Never commit or paste the keystore or password into source files or chat. This remains development signing, not a permanent Play Store signing identity. When switching from an earlier ephemeral-signed install to a persistent key for the first time, uninstall the old app before installing the new one.

### Build a signed Google Play App Bundle (AAB)

The separate **Android AAB Builder** workflow uses `cargo-ndk` to compile the Rust/Slint native library and Gradle to package a signed Android App Bundle. It runs automatically on pushes to `main` and `genetics-depth-foundation`, and can also be started manually from **Actions → Android AAB Builder → Run workflow**. It intentionally does not run for pull requests: the workflow uses a private upload key, so signing secrets must never be exposed to untrusted pull-request code.

#### One-time upload-key setup

Create a dedicated, long-lived Play upload keystore on a trusted machine. Do not reuse the temporary APK development key, commit the keystore, or send it through chat.

```sh
keytool -genkeypair -v \
  -keystore human-genetics-upload.jks \
  -alias human-genetics-upload \
  -keyalg RSA -keysize 2048 -validity 10000
```

Keep the keystore and both passwords in a secure backup. Then encode the keystore for a GitHub Actions secret:

```sh
base64 -w 0 human-genetics-upload.jks
```

In the repository, open **Settings → Secrets and variables → Actions → New repository secret** and create these four secrets:

| Secret | Value |
|---|---|
| `ANDROID_UPLOAD_KEYSTORE_BASE64` | The complete base64 output from the command above |
| `ANDROID_UPLOAD_STORE_PASSWORD` | The keystore password |
| `ANDROID_UPLOAD_KEY_ALIAS` | `human-genetics-upload` |
| `ANDROID_UPLOAD_KEY_PASSWORD` | The private-key password |

The workflow checks all four secrets and verifies the keystore and alias before signing. If a secret is missing or invalid, the release build fails rather than producing an unsigned bundle.

You can also export the public upload certificate if Play Console asks for it:

```sh
keytool -export -rfc \
  -keystore human-genetics-upload.jks \
  -alias human-genetics-upload \
  -file human-genetics-upload-certificate.pem
```

The private keystore must remain backed up. The public certificate is safe to register with Google Play. For a new Play Store app, enroll in **Play App Signing** and use this key as the upload key; Google Play then signs the APKs delivered to users. If the app already has a Play Console upload certificate, use the matching existing upload key instead of creating a different one.

Each workflow run assigns a unique version code (`1,000,000 + GitHub Actions run number`) and takes the human-readable version name from `Cargo.toml`. If this app already has a Play Store release with a version code above that range, adjust the version-code base before uploading.

After the first successful run, download **Human-Genetics-Android-AAB** from the workflow run's **Artifacts** section. It contains the signed `human-genetics-reader.aab` and the public upload certificate. Upload the AAB to the appropriate track in Google Play Console; the workflow does not publish to the Play Store automatically.

### Build locally with one command

On a Linux machine with internet access, run:

\`\`\`sh
chmod +x scripts/run-android-build.sh
./scripts/run-android-build.sh
\`\`\`

The script installs missing Rust/Android tooling when possible, runs the project checks, cross-compiles, signs and verifies the APK, then writes:

\`dist/human-genetics-arm64.apk\`

Useful options:

\`\`\`sh
./scripts/run-android-build.sh --refresh            # fast-forward from origin/main first
./scripts/run-android-build.sh --push               # push this branch and create a PR with gh
./scripts/run-android-build.sh --wait               # push, wait for Actions, download the APK artifact
./scripts/run-android-build.sh --skip-system-deps   # skip apt package installation
./scripts/run-android-build.sh --skip-tests         # skip cargo check/test and Python validation
\`\`\`

The \`--wait\` option requires the GitHub CLI (`gh`) to be installed and authenticated. It also requires the workflow to exist on the default branch and the selected branch to have an enabled push trigger.

### Install or update the APK

Transfer the APK to your Android phone and open it, allowing installation from your file manager if prompted. Alternatively, with USB debugging enabled:

\`\`\`sh
adb install -r dist/human-genetics-arm64.apk
\`\`\`

The \`-r\` flag reinstalls the app while preserving its local app data, including bookmarks, reading position and saved preferences.

## Repository layout

~~~~text
.
├── content/
│   ├── chapter-01.txt
│   ├── chapter-02.txt
│   ├── chapter-03.txt
│   ├── chapter-04.txt
│   ├── chapter-05.txt
│   ├── chapter-06.txt
│   ├── chapter-07.txt
│   ├── chapter-08.txt
│   ├── chapter-09.txt
│   └── one-liners.txt
├── assets/
│   ├── human-genetics-icon.svg
│   ├── human-genetics-icon.png
│   └── mindmaps/
│       ├── src/
│       │   ├── chapter-04-single-gene-inheritance.puml
│       │   └── chapter-09-dna-structure-replication.puml
│       └── rendered/
│           ├── chapter-04-single-gene-inheritance.svg
│           └── chapter-09-dna-structure-replication.svg
│   ├── diagrams/
│   │   ├── pedigrees/
│   │   │   └── chapter-04-autosomal-patterns.svg
│   │   └── punnett/
│   │       └── chapter-04-autosomal-recessive-cross.svg
│   └── web-figures/
│       ├── ATTRIBUTION.md
│       └── chapter-09/
│           ├── dna-double-helix.svg
│           ├── replication-fork.svg
│           └── pcr-cycle.svg
├── android/
│   ├── app/
│   │   ├── build.gradle.kts
│   │   └── src/main/AndroidManifest.xml
│   ├── build.gradle.kts
│   ├── gradle.properties
│   └── settings.gradle.kts
├── android-res/
│   ├── drawable/
│   ├── mipmap-anydpi/
│   ├── mipmap-anydpi-v26/
│   ├── mipmap-xxxhdpi/
│   └── values/
├── .github/
│   └── workflows/
│       ├── android-aab.yml
│       ├── android-apk.yml
│       └── rust-checks.yml
├── scripts/
│   ├── fetch-web-figures.sh
│   ├── render-mindmaps.sh
│   └── run-android-build.sh
├── Cargo.lock
├── docs/
│   ├── architecture.md
│   ├── content-format.md
│   ├── research-sources.md
│   ├── genetics-curriculum.md
│   ├── content-authoring-standard.md
│   └── roadmap.md
├── src/
│   ├── book.rs
│   ├── content.rs
│   ├── lib.rs
│   ├── main.rs
│   └── storage.rs
├── tools/
│   └── import_pdf.py
├── ui/
│   └── app-window.slint
├── build.rs
└── Cargo.toml
~~~~

## PlantUML mindmaps

Chapter mindmaps are authored as `.puml` files under `assets/mindmaps/src/` and bundled as SVGs under `assets/mindmaps/rendered/`. GitHub Actions regenerates the SVGs with the checksum-pinned PlantUML renderer before compiling the native app. The Slint reader displays each map inside its chapter with two-axis panning; the SVG is bundled locally, so it works offline. Original pedigree and Punnett-square diagrams are stored in `assets/diagrams/` and displayed only in the chapters where they teach a specific inheritance pattern or probability calculation.

To render after editing a mindmap on Ubuntu (Java 17+ and curl required):

```sh
bash scripts/render-mindmaps.sh
bash scripts/fetch-web-figures.sh
```

Web figures are downloaded from Wikimedia Commons, verified against their published SHA-1 checksums, and bundled into the APK. The app makes no network request to display them. Full creator, source and license details are in `assets/web-figures/ATTRIBUTION.md`.

## Quality checks

~~~~sh
cargo fmt --check
cargo check --all-targets
cargo test
~~~~

GitHub Actions runs the Rust checks on pushes and pull requests. The Android APK Builder produces a testable arm64 APK; the separate Android AAB Builder produces an upload-key-signed ARM64 App Bundle for Google Play on trusted branch pushes or manual dispatch.

## Privacy

No account, analytics, advertising or cloud sync is used. Search indexes, bookmarks, reading state and any imported textbook package remain local to the device.


## New study tools

- **MCQ Practice:** a dedicated interactive tab containing 156 MCQs from Chapters 1, 2 and 4–13. Learners can filter by chapter, select one of four options, check answers, read explanations, track a session score and reset a session. Chapter 2 retains its short-answer self-test alongside its new MCQ bank; Chapter 3 remains short-answer-only until its chapter upgrade.
- **Reader palettes:** switch between teal, violet and amber accents while retaining light/dark mode.
- **Mindmaps:** 25 PlantUML maps cover all thirteen chapters. They are rendered as offline SVGs and open in the existing full-screen zoom/pan viewer.
