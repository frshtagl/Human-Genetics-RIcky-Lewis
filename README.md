# Human Genetics Reader

An offline-first human genetics study companion and optional original-page reader, built with Rust and Slint for desktop and Android.

The project has two independent content layers:

1. **Built-in high-yield study guide.** Original, expanded explanations for Chapters 1–3 and 5 are compiled into the application. Chapter 4 is awaiting its source PDF rather than being invented. They include core concepts, memory points, common exam confusions and self-test questions. This layer works without images, PDFs, an account or an internet connection.
2. **Optional private textbook package.** Run the local importer on your own PDFs to add the original page images and extracted page text. This package remains on your device and is not committed to this public repository.

## What is included

- Chapter library for supplied Chapters 1–3 and 5, with Chapter 4 awaiting its source.
- Expanded text-first study notes for Chapters 1–3 and 5, available offline.
- Chapter 5 includes deeper molecular explanations, clinical examples, worked inheritance and linkage problems, comparison tables, a glossary and 20 explained MCQs.
- SQLite FTS5 search across study notes and, when installed, imported textbook pages.
- Search results that open the matching study chapter or original page.
- Local bookmarks for study chapters and original pages.
- Original page reader with previous/next navigation when a local package is present.
- Text-only package generation when you do not want page images.
- Rust + Slint native UI; no HTML runtime is used by the application.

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

Copy the front matter and supplied chapter PDFs (Chapters 1–3 and 5; five PDFs total) into incoming/ using the filenames shown in book-config.example.json. Chapter 4 is not included because its source has not yet been supplied. Copy the config to book-config.local.json; edit paths only if your filenames differ. Then run:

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

## Android

Slint's Android backend requires Android SDK/NDK tooling and Android API 26 or newer.

~~~~sh
rustup target add aarch64-linux-android
cargo install cargo-apk2
cargo apk2 build --target aarch64-linux-android --lib --release
~~~~

Set ANDROID_HOME, ANDROID_NDK_ROOT and, if needed, JAVA_HOME. See the [official Slint Android guide](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/).

The built-in study guide is included in the app. The current Android build looks for an optional page package in its private data directory under book-package/. It does not yet include an in-app file picker for installing that package; without it, the app remains fully usable in text-first mode.

### Download an automatically built APK

The **Android APK Builder** workflow in `.github/workflows/android-apk.yml` builds a signed arm64 APK on GitHub's runners. It runs automatically for pushes to `main` and `agent/**` branches, for pull requests targeting `main`, and on demand.

To build and download an APK manually:

1. Open the repository on GitHub and select the **Actions** tab.
2. Select **Android APK Builder** in the left-hand workflow list.
3. Choose **Run workflow**, select the branch to build, and confirm.
4. Wait for the run to finish successfully.
5. Open the completed run and download the **Human-Genetics-Reader-Android-APK** artifact from the **Artifacts** section.
6. Extract the downloaded archive to obtain `human-genetics-reader-arm64.apk`.

The workflow uses an ephemeral development signing key generated during the run. No signing secrets or keystores are committed to the repository.

### Build the APK locally with one command

`scripts/run-android-build.sh` installs the required toolchain pieces when possible, runs the checks, cross-compiles, signs, verifies, and writes `dist/human-genetics-reader-arm64.apk`.

~~~~sh
./scripts/run-android-build.sh
~~~~

Useful options:

~~~~sh
./scripts/run-android-build.sh --refresh            # fetch and fast-forward before building
./scripts/run-android-build.sh --push               # push the branch and create a PR with gh
./scripts/run-android-build.sh --wait               # push, wait for Actions, download the artifact
./scripts/run-android-build.sh --skip-system-deps   # skip apt package installation
./scripts/run-android-build.sh --skip-tests         # skip cargo check/test
~~~~

### Install the APK on an Android phone

1. Download and extract the APK artifact as described above.
2. Transfer `human-genetics-reader-arm64.apk` to the phone, or connect the phone with USB debugging and run:

~~~~sh
adb install -r human-genetics-reader-arm64.apk
~~~~

3. If installing directly on the phone, allow installation from the file manager or browser you use, then open the APK.
4. Launch **Human Genetics Reader** from the app drawer.

The APK targets 64-bit ARM devices (`arm64-v8a`) with Android 8.0 (API 26) or newer. Because it is development-signed, Android may show an "unknown app" warning; that is expected for sideloaded builds.

### Update the app and build another APK

1. Commit and push changes to `main` (or open a pull request that is merged to `main`).
2. GitHub Actions starts **Android APK Builder** automatically; you can also run it manually as described above.
3. Download the newest artifact and install it with `adb install -r` or by opening the downloaded APK on the phone. The `-r` flag keeps existing local bookmarks and reading progress.

Only one workflow build per branch runs at a time; a newer push cancels an older in-progress build for the same branch.

## Repository layout

~~~~text
.
├── .github/
│   └── workflows/
│       ├── android-apk.yml
│       └── rust-checks.yml
├── content/
│   ├── chapter-01.txt
│   ├── chapter-02.txt
│   ├── chapter-03.txt
│   └── chapter-05.txt
├── docs/
│   ├── architecture.md
│   ├── content-format.md
│   ├── research-sources.md
│   └── roadmap.md
├── scripts/
│   └── run-android-build.sh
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
├── Cargo.lock
└── Cargo.toml
~~~~

## Quality checks

~~~~sh
cargo fmt --check
cargo check --all-targets
cargo test
~~~~

GitHub Actions runs the Rust checks on pushes and pull requests. The separate **Android APK Builder** workflow repeats those checks and then cross-compiles, signs, verifies, and uploads the arm64 APK.

## Privacy

No account, analytics, advertising or cloud sync is used. Search indexes, bookmarks, reading state and any imported textbook package remain local to the device.
