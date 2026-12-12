#!/usr/bin/env python3
"""Regression guard for the signed Android App Bundle release pipeline."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
workflow = (ROOT / ".github" / "workflows" / "android-aab.yml").read_text(encoding="utf-8")
gradle = (ROOT / "android" / "app" / "build.gradle.kts").read_text(encoding="utf-8")

required_steps = [
    "Render PlantUML mindmaps",
    "Validate chapters, mindmaps, one-liners and MCQs",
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
    "study-library-ch10-13-mcqs",
    "github.event.pull_request.head.repo.full_name == github.repository",
    "cargo check --all-targets",
    "cargo test",
    "cargo ndk",
    "--link-libcxx-shared",
    "ANDROID_UPLOAD_KEYSTORE_BASE64",
    "ANDROID_UPLOAD_STORE_PASSWORD",
    "ANDROID_UPLOAD_KEY_ALIAS",
    "ANDROID_UPLOAD_KEY_PASSWORD",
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
]:
    if token not in gradle:
        raise SystemExit(f"Gradle release-signing guard is missing: {token}")

print("AAB release contract passed: build gates, persistent upload-key checks, signer identity, ARM64 contents and artifact upload are present.")
