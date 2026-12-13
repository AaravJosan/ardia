# Ardia for Android

The native app uses Compose, WebView and the Rust mobile core. The default build installs as Ardia Rust
(`com.shivamhwp.ardiarust`) alongside Expo. The release workflow still ships Expo.

## Build

From the repository root, run `cd apps/android`, then
`./gradlew :app:assembleDebug :app:testDebugUnitTest :ardia-mobile:testDebugUnitTest`.
Use `-Pardia.core.abis=arm64-v8a` for a phone or `-Pardia.core.abis=x86_64` for an Intel emulator.
`-PardiaBuildRoot=<absolute-directory>` redirects Gradle output.

The engine and app share Kotlin sources from `packages/phone/android`. The design module, launcher artwork
and material palettes come from `apps/phone`. Keep those sources available when building without Expo.

## Test an upgrade

Use a disposable profile. Install an Expo development build as `com.ardia.browser.android.dev`, create
tabs, history and settings, then build with `-PardiaUpgradeTarget=dev` and install the APK as an update.
That build signs with the public Android debug key in `apps/phone/android/app/debug.keystore`, the same key
as the Expo development build, so Android accepts the update. Default and store builds don't use it.
Uninstalling first deletes the data under test.

The native app reads a staged copy of `files/SQLite/browser.db` and its journal. It imports open and
archived tabs, tab state, history and supported preferences. It also carries over blocking preferences
and copies tab pictures. A newer schema stops the upgrade. An interrupted import needs its source
to finish. A corrupt source can be retried after repair.

The native app keeps pending Expo sync changes in the previous store. It pauses new pairing when it
detects an existing Expo pairing, saved sync data or unreadable sync settings. Browsing still works.
Keep a separate copy of the original profile for recovery. Rollback is unsupported. The two databases
diverge after import, and both apps can modify the same WebView cookies and site storage.

## Optional features

- Pair by scanning a Mac code or entering a recovery phrase. Select a sync folder or configure Drive with
  `ARDIA_RUST_GOOGLE_DRIVE_ANDROID_CLIENT_ID` for the development build. Register the exact package and
  signing certificate in the same Google project as the Mac client.
- Password filling requires a compatible WebView, synced logins and device authentication.
- Browse for Me and Pinch to Summarize can use a connected ChatGPT plan. Reader supports images, text
  sizes, typefaces and themes.
- To enable Talk to Me, run `apps/phone/scripts/build-phonon-android --abi arm64-v8a --print-dir` from
  the repository root. Pass the printed directory as `-PardiaPhononDir=<directory>` and select the same
  ABI when building. The APK includes the engine and its third-party notices.
- Usage sharing is optional. Only a release build with the store package can send reports. General
  settings lists the fields under What's Sent.

## Release candidate

`-PardiaUpgradeTarget=store` selects `com.ardia.browser.android` and disables debug builds and debug signing.
Pass `-PardiaVersionName` and `-PardiaVersionCode` from `apps/phone/scripts/android-version.ts`, the Phonon
directory, and the matching ABIs. This produces an unsigned release APK. For Drive use
`ARDIA_GOOGLE_DRIVE_ANDROID_CLIENT_ID`. Verify migration, pairing, rollback and the release certificate
before distributing an update.
