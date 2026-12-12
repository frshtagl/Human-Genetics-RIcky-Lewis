#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

ANDROID_API="35"
BUILD_TOOLS="35.0.0"
NDK_VERSION="30.0.16248370"
RUST_TARGET="aarch64-linux-android"
APK_NAME="human-genetics-reader-arm64.apk"
CMDLINE_TOOLS_URL="https://dl.google.com/android/repository/commandlinetools-linux-13114758_latest.zip"

REFRESH=0
PUSH=0
WAIT=0
SKIP_TESTS=0
SKIP_SYSTEM_DEPS=0

log() { printf '\n==> %s\n' "$*"; }
warn() { printf 'warning: %s\n' "$*" >&2; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }

usage() {
  cat <<'EOF'
Usage: scripts/run-android-build.sh [options]

Build, verify, and optionally publish the Android APK.

Options:
  --refresh             Fetch origin and fast-forward the current branch
  --push                Push the current branch and open a pull request with gh
  --wait                Wait for the GitHub Actions run and download its artifact
  --skip-tests          Skip cargo check/test and Python validation
  --skip-system-deps    Do not install Slint Linux/Java build packages with apt
  -h, --help            Show this help

Without --push/--wait, the script only builds dist/human-genetics-reader-arm64.apk.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --refresh) REFRESH=1 ;;
    --push) PUSH=1 ;;
    --wait) WAIT=1 ;;
    --skip-tests) SKIP_TESTS=1 ;;
    --skip-system-deps) SKIP_SYSTEM_DEPS=1 ;;
    -h|--help) usage; exit 0 ;;
    *) die "unknown option: $1" ;;
  esac
  shift
done

if [ "$WAIT" = "1" ]; then
  PUSH=1
fi

TMP_DIR="$(mktemp -d)"
cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

log "Checking repository state"
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || die "not a git repository"
BRANCH="$(git branch --show-current)"
[ -n "$BRANCH" ] || die "detached HEAD; check out a branch first"

if [ "$REFRESH" = "1" ]; then
  if ! git diff --quiet || ! git diff --cached --quiet; then
    die "working tree has uncommitted changes; commit or stash them before --refresh"
  fi
  log "Refreshing from origin/main"
  git fetch origin
  git merge --ff-only origin/main
fi

install_system_deps() {
  [ "$SKIP_SYSTEM_DEPS" = "1" ] && return 0
  command -v apt-get >/dev/null 2>&1 || { warn "apt-get not available; skipping system packages"; return 0; }
  command -v sudo >/dev/null 2>&1 || { warn "sudo not available; skipping system packages"; return 0; }

  log "Installing Linux build dependencies"
  sudo apt-get update
  sudo apt-get install -y \
    clang \
    curl \
    unzip \
    libfontconfig1-dev \
    libfreetype6-dev \
    libxkbcommon-dev \
    libwayland-dev \
    libegl1-mesa-dev \
    libx11-dev \
    libx11-xcb-dev \
    libxcb1-dev \
    libxcb-render0-dev \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev
}

ensure_rust() {
  if ! command -v cargo >/dev/null 2>&1; then
    log "Installing Rust stable"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
    # shellcheck disable=SC1091
    source "$HOME/.cargo/env"
  fi
  command -v rustup >/dev/null 2>&1 || die "rustup is required but not available"
  rustup target add "$RUST_TARGET"
}

ensure_java() {
  command -v java >/dev/null 2>&1 || die "Java 17 or newer is required"
  local major
  major="$(java -version 2>&1 | sed -n 's/.*version "\([0-9][0-9]*\).*/\1/p' | head -n 1)"
  if [ -n "$major" ] && [ "$major" -lt 17 ]; then
    die "Java 17 or newer is required (found Java $major)"
  fi
  command -v keytool >/dev/null 2>&1 || die "keytool is required for development signing"
}

ensure_android_sdk() {
  local sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}"
  if [ -z "$sdk" ]; then
    for candidate in "$HOME/android-sdk" "$HOME/Android/Sdk" "/usr/lib/android-sdk"; do
      if [ -d "$candidate" ]; then
        sdk="$candidate"
        break
      fi
    done
  fi
  [ -n "$sdk" ] || sdk="$HOME/android-sdk"

  export ANDROID_SDK_ROOT="$sdk"
  export ANDROID_HOME="$sdk"

  local sdkmanager=""
  if command -v sdkmanager >/dev/null 2>&1; then
    sdkmanager="$(command -v sdkmanager)"
  else
    local found
    found="$(find "$sdk/cmdline-tools" -type f -name sdkmanager 2>/dev/null | sort | tail -n 1 || true)"
    if [ -n "$found" ]; then
      sdkmanager="$found"
    fi
  fi

  if [ -z "$sdkmanager" ]; then
    log "Installing Android command-line tools"
    mkdir -p "$sdk/cmdline-tools"
    curl -fsSL "$CMDLINE_TOOLS_URL" -o "$TMP_DIR/cmdline-tools.zip"
    rm -rf "$sdk/cmdline-tools/latest" "$TMP_DIR/cmdline-tools"
    unzip -q "$TMP_DIR/cmdline-tools.zip" -d "$TMP_DIR"
    mv "$TMP_DIR/cmdline-tools" "$sdk/cmdline-tools/latest"
    sdkmanager="$sdk/cmdline-tools/latest/bin/sdkmanager"
  fi

  export PATH="$(dirname "$sdkmanager"):$sdk/platform-tools:$PATH"
  export ANDROID_NDK_ROOT="$sdk/ndk/$NDK_VERSION"

  local need_install=0
  [ -d "$sdk/platforms/android-$ANDROID_API" ] || need_install=1
  [ -d "$sdk/build-tools/$BUILD_TOOLS" ] || need_install=1
  [ -d "$ANDROID_NDK_ROOT" ] || need_install=1

  if [ "$need_install" = "1" ]; then
    log "Installing Android platform, build tools, and NDK"
    yes | "$sdkmanager" --licenses >/dev/null 2>&1 || true
    "$sdkmanager" --install \
      "platforms;android-$ANDROID_API" \
      "build-tools;$BUILD_TOOLS" \
      "ndk;$NDK_VERSION"
  fi

  [ -d "$sdk/platforms/android-$ANDROID_API" ] || die "Android platform $ANDROID_API is missing"
  [ -d "$sdk/build-tools/$BUILD_TOOLS" ] || die "Android build tools $BUILD_TOOLS are missing"
  [ -d "$ANDROID_NDK_ROOT" ] || die "Android NDK $NDK_VERSION is missing at $ANDROID_NDK_ROOT"
}

ensure_cargo_apk2() {
  local installed=""
  if cargo apk2 --version >/dev/null 2>&1; then
    installed="$(cargo apk2 --version 2>/dev/null | awk '{print $NF}')"
  fi
  if [ "$installed" != "1.5.0" ]; then
    log "Installing cargo-apk2 1.5.0"
    cargo install cargo-apk2 --version 1.5.0 --force
  fi
}

run_checks() {
  [ "$SKIP_TESTS" = "1" ] && return 0
  log "Running Rust checks"
  cargo check --all-targets
  log "Running Rust tests"
  cargo test

  log "Validating importer and example configuration"
  local python="python3"
  if ! "$python" -c 'import sys; raise SystemExit(0 if sys.version_info >= (3, 9) else 1)' 2>/dev/null; then
    if command -v python3.12 >/dev/null 2>&1; then
      python="python3.12"
    elif command -v python3.11 >/dev/null 2>&1; then
      python="python3.11"
    fi
  fi
  "$python" -m py_compile tools/import_pdf.py
  "$python" -m json.tool book-config.example.json >/dev/null
}

build_apk() {
  log "Creating ephemeral development signing key"
  export CARGO_APK_RELEASE_KEYSTORE="$TMP_DIR/release.keystore"
  export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="android"
  keytool -genkeypair -v \
    -keystore "$CARGO_APK_RELEASE_KEYSTORE" \
    -storepass "$CARGO_APK_RELEASE_KEYSTORE_PASSWORD" \
    -keypass "$CARGO_APK_RELEASE_KEYSTORE_PASSWORD" \
    -alias androiddebugkey \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US" >/dev/null 2>&1

  log "Building Android APK"
  cargo apk2 build --target "$RUST_TARGET" --lib --release

  local apk
  apk="$(find target/release/apk -maxdepth 1 -type f -name '*.apk' ! -name '*-unaligned.apk' | sort | head -n 1)"
  [ -n "$apk" ] || die "cargo-apk2 did not produce an APK"

  unzip -l "$apk" | grep -q 'lib/arm64-v8a/' || die "APK is missing arm64-v8a native libraries"

  log "Verifying APK signature"
  "$ANDROID_SDK_ROOT/build-tools/$BUILD_TOOLS/apksigner" verify --verbose "$apk"

  mkdir -p dist
  cp "$apk" "dist/$APK_NAME"
  log "APK ready: dist/$APK_NAME"
}

push_and_pr() {
  git diff --quiet && git diff --cached --quiet || die "working tree has uncommitted changes; commit them before --push"

  log "Pushing branch $BRANCH"
  git push -u origin "$BRANCH"

  if ! command -v gh >/dev/null 2>&1; then
    warn "gh is not installed; push succeeded but no pull request was created"
    printf 'Create a PR: https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/compare/main...%s?expand=1\n' "$BRANCH"
    return 0
  fi

  if ! gh auth status >/dev/null 2>&1; then
    warn "gh is not authenticated; push succeeded but no pull request was created"
    return 0
  fi

  local existing
  existing="$(gh pr list --head "$BRANCH" --json url --jq '.[0].url' 2>/dev/null || true)"
  if [ -n "$existing" ] && [ "$existing" != "null" ]; then
    log "Pull request already exists: $existing"
  else
    log "Creating pull request"
    gh pr create \
      --base main \
      --head "$BRANCH" \
      --title "ci: add automated Android APK builds" \
      --body "Adds the Android APK Builder workflow and local APK build script. The workflow runs the Rust checks, cross-compiles the arm64 Slint app, signs it with an ephemeral development key, verifies the package, and uploads the APK artifact."
  fi
}

wait_for_workflow() {
  command -v gh >/dev/null 2>&1 || die "gh is required for --wait"
  gh auth status >/dev/null 2>&1 || die "gh must be authenticated for --wait"

  log "Waiting for the Android APK Builder workflow"
  local run_id
  for _ in $(seq 1 30); do
    run_id="$(gh run list --workflow android-apk.yml --branch "$BRANCH" --limit 1 --json databaseId --jq '.[0].databaseId' 2>/dev/null || true)"
    [ -n "$run_id" ] && [ "$run_id" != "null" ] && break
    sleep 5
  done
  [ -n "$run_id" ] && [ "$run_id" != "null" ] || die "could not find a workflow run for $BRANCH"

  gh run watch "$run_id" --exit-status
  gh run download "$run_id" --name Human-Genetics-Reader-Android-APK --dir "$TMP_DIR/artifact"

  local downloaded
  downloaded="$(find "$TMP_DIR/artifact" -type f -name '*.apk' | head -n 1)"
  [ -n "$downloaded" ] || die "workflow artifact did not contain an APK"
  mkdir -p dist
  cp "$downloaded" "dist/$APK_NAME"
  log "Downloaded APK: dist/$APK_NAME"
}

install_system_deps
ensure_rust
ensure_java
ensure_android_sdk
ensure_cargo_apk2
if ! bash "$ROOT/scripts/render-mindmaps.sh"; then
  warn "PlantUML rendering unavailable; using committed SVG previews"
fi
if ! bash "$ROOT/scripts/fetch-web-figures.sh"; then
  warn "Web figure download unavailable; using committed preview assets"
fi
run_checks
build_apk

if [ "$PUSH" = "1" ]; then
  push_and_pr
fi

if [ "$WAIT" = "1" ]; then
  wait_for_workflow
fi

log "Done"
printf 'APK: %s/dist/%s\n' "$ROOT" "$APK_NAME"
