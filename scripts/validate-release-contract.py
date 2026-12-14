#!/usr/bin/env python3
"""Regression guard for the signed Android App Bundle release pipeline."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
workflow = (ROOT / ".github" / "workflows" / "android-aab.yml").read_text(encoding="utf-8")
gradle = (ROOT / "android" / "app" / "build.gradle.kts").read_text(encoding="utf-8")
apk_workflow = (ROOT / ".github" / "workflows" / "android-apk.yml").read_text(encoding="utf-8")
cargo_manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")

required_steps = [
    "Render PlantUML mindmaps",
    "Validate chapter mindmaps and one-liners",
    "Validate Android AAB release contract",
    "Run Rust compilation checks",
    "Run Rust tests",
    "Verify Slint Android SDK input",
    "Build ARM64 Rust native library for Gradle",
    "Verify native libraries",
    "Configure permanent Play upload key",
    "Build signed Android App Bundle",
    "Verify AAB signature and contents",
    "Upload signed AAB artifact",
]
missing = [name for name in required_steps if f"- name: {name}" not in workflow]
if missing:
    raise SystemExit("AAB workflow is missing required release gates: " + ", ".join(missing))

required_workflow_tokens = [
    "workflow_dispatch",
    "branches:",
    "genetics-depth-foundation",
    "github.event.pull_request.head.repo.full_name == github.repository",
    "cargo check --all-targets",
    "cargo test",
    "cargo ndk",
    "--link-libcxx-shared",
    "ANDROID_UPLOAD_KEYSTORE_BASE64",
    "ANDROID_UPLOAD_STORE_PASSWORD",
    "ANDROID_UPLOAD_KEY_ALIAS",
    "ANDROID_UPLOAD_KEY_PASSWORD",
    'ANDROID_PLATFORM: "android-36"',
    'ANDROID_BUILD_TOOLS: "36.0.0"',
    "keytool -list -storetype PKCS12",
    "keytool -export -rfc -storetype PKCS12",
    "jarsigner -verify",
    "keytool -printcert -file",
    "keytool -printcert -jarfile",
    "EXPECTED_CERT_SHA256",
    "ACTUAL_CERT_SHA256",
    '"$EXPECTED_CERT_SHA256" != "$ACTUAL_CERT_SHA256"',
    'grep -qi "jar verified"',
    "base/lib/arm64-v8a/libhuman_genetics_reader.so",
    "Human-Genetics-Android-AAB",
    "if-no-files-found: error",
]
missing_tokens = [token for token in required_workflow_tokens if token not in workflow]
if missing_tokens:
    raise SystemExit("AAB workflow has lost a required release invariant: " + ", ".join(missing_tokens))

for token in [
    "if (releaseTaskRequested && !hasUploadSigning)",
    'signingConfigs.getByName("release")',
    'applicationId = "com.frst.humangeneticsreader"',
    "compileSdk = 36",
    'buildToolsVersion = "36.0.0"',
    "targetSdk = 36",
    'storeType = "PKCS12"',
]:
    if token not in gradle:
        raise SystemExit(f"Gradle release/SDK configuration is missing: {token}")

for token in ['ANDROID_PLATFORM: "android-36"', 'ANDROID_BUILD_TOOLS: "36.0.0"']:
    if token not in apk_workflow:
        raise SystemExit(f"APK workflow is not configured for API 36: {token}")

if "target_sdk_version = 36" not in cargo_manifest:
    raise SystemExit("Cargo APK metadata must target Android API 36.")

print("Android release contract passed: API 36 compile/target SDK, APK/AAB toolchains, persistent PKCS12 upload signing, signer identity, ARM64 contents and artifact upload are enforced.")
