# Ardia winter icons

The winter mark has a glacier ridge (`#A8C8E2`), a spruce ridge (`#163846`) and a solstice sun (`#EEC15E`). Preserve the same silhouette and layer order in every palette. Keep the Dev build’s circuit board visible. Use the single-color silhouette for template images.

## Regeneration

Use Python 3 with Pillow and WebP support on a Mac with Xcode 26 and Icon Composer. Run from the repository root.

```sh
python3 assets/brand/ardia/build.py
python3 assets/brand/ardia/install.py
python3 assets/brand/ardia/phone_app_icons.py
node --test apps/phone/scripts/appIconSet.test.mjs
```

- The primary Icon Composer documents live in `crates/ardia-app/resources/AppIcon.icon` and `apps/phone/ios/App/AppIcon.icon`. Keep the light, dark and tinted layers in sync. The 1024 px reference exports in `source/` are the glass tile, the gradient mark and the flat mark. Refresh these first when changing the silhouette or primary colors.
- `build.py` reads the original layer masks and writes the Mac sizes, opaque touch icon, monochrome glyph and separate New Tab animation layers at 1×, 2× and 3× to `output/brand/ardia/final/`.
- `install.py` installs the Mac catalog, Dev layers, New Tab assets, iOS action icon, touch icons, docs favicons, Chromium product images, notification helper catalog and Windows ICO. Changing engine inputs takes effect in the next engine builds. Keep the Windows ICO sizes and Android adaptive safe area intact.
- `phone_app_icons.py` renders all seven glass and seven minimal choices from the same palette definitions. It updates Mac alternates, iOS alternates, Android adaptive layers and Settings previews. The default Android launcher also has a vector fallback. Keep its gradients aligned with the React Native, Swift and Kotlin logo components. Keep the existing choice identifiers so saved preferences still resolve.
- `python3 assets/brand/ardia/phone_app_icons.py --report` compares the centers of Mac and phone artwork without writing files. Check the edges visually at 16, 32 and 64 px. Check all four corners on phone previews. Phone tiles must be opaque so the OS can mask them.

When changing the primary art, also check the site and dashboard headers, docs wordmarks, favicon, share cards, press kit, onboarding and Raycast icon. The site splits the sun and hills for animation. Keep their transparent bounds aligned.

## Chromium favicons

The two `components/resources/default_*_percent/chromium/favicon_product.png` files are inputs to the published step 3 patch bases. Keep those originals intact. Generate the current 16 px and 32 px icons in `chrome/app/theme/default_*_percent/common/favicon_ntp.png`. The Chromium and Windows layers install each into both slots in step 4. Run `python3 -m unittest discover -s scripts/engine/tests` and `python3 scripts/engine/series-zero-fuzz.py --platform all --offsets warn` after changing the layer.
