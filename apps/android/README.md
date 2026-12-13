# Ardia for Android (native)

A native Android build of the phone app: Kotlin and Jetpack Compose for the interface, the system WebView for pages,
and the shared Rust core (`crates/ardia-mobile`, through UniFFI) for tabs, history, bookmarks, downloads, settings and
the omnibox. It runs beside the production Expo app as its own app, `com.shivamhwp.ardiarust` ("Ardia Rust"), and
is never published to a store.

## Modules

| Module | What it is |
| --- | --- |
| `:app` | The Compose app: start page, page with the floating Material bar, search sheet, tab deck, Archive, Library, Settings. |
| `:engine` | The Expo app's page engine (`packages/phone/android`, packages `com.ardia.browser` and `com.ardia.browsing`, plus `PageGestures` and `MotionPlan`), shared at build time, never copied into this folder. `PageFrame` wraps its gestures (edge swipes, pull to refresh) for Compose. Saved passwords are not wired, so `com.ardia.logins` here is the no-passwords variant. |
| `:design` | The phone's Compose design module (`apps/phone/android/ardia-design`): symbols, logo, profile looks. |
| `:ardia-mobile` | `packages/mobile-core/android`: `libardia_mobile.so` and the generated Kotlin (`com.ardia.mobile`). |

Colours come from `apps/phone/src/lib/material/schemes.ts` (generated into `SeededSchemes.kt` at build time) or the
wallpaper on Android 12 and later, the same choice the Expo app makes. The launcher icon is the phone app's.

## Build

```sh
cd apps/android
./gradlew :app:assembleDebug -Pardia.core.abis=arm64-v8a,x86_64
```

Build output goes to `/tmp/ardia-8706/android-build` (override with `-PardiaBuildRoot=<dir>`). The first build runs
`scripts/mobile/build-android-core.sh` for each ABI, which takes several minutes; later builds skip it when the Rust
inputs are unchanged. Release builds are signed with the debug key and are for side-loading only.
