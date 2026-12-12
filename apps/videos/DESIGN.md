# Ardia launch films

Start with a decision someone makes in Ardia. Follow it through to the result. In the winter film a reader switches to a walking guide, peeks at a lake and keeps both pages open.

## Capture

Use the shared demo look in `scripts/fixes/demo-look.json` and `DEMO_SETTINGS` in `scripts/fixes/sessions-lib.mjs`. These are the default profile’s appearance values saved for isolated shoots. The dark appearance gives the sidebar its muted plum grain, translucent tiles and warm graphite edge. Use the sidebar address field and the top New Tab row. Older regression scenes with fixed coordinates retain their original toolbar geometry.

Record a hidden scratch window at 2× with `scripts/demo-rec.swift`. Include the composited window for glass. A frame tap can lose the backdrop and leave the sidebar black. Inspect the first frame before continuing. Seed sample pages, tabs and folders. Never film personal data.

## Nightly films

Hold one browser window and one page in a continuous take. Move closer to the control and vary perspective between actions. Keep the camera steady during input. Let the surrounding painting move in parallax and change light with the theme. Keep paint off the browser. Leave out hardware, display bezels and reverse product shots.

Show one change at a time. Keep interactions at recorded speed. When slowing a detail for inspection, show the playback rate beside the version on both passes. Present before and after in sequence at matching coordinates. Only a purely visual difference warrants two simultaneous, tightly aligned detail crops. Keep the same window visible through all motion. Avoid scene cuts, title cards, wipes and synthetic clicks. Let brief sentence-case Allo captions occupy the space beside the window. Use Martian Mono for the release number.

Check the latest published tag against the build in the recording. A pending release note can be ahead of the available build. In 0.2.51-nightly.6 the Work and Personal tabs share a URL and use separate container cookies. Switch at frames 201 and 297, hover Work from 394 to 535, then hover the address field from 626 to 713. The page and account names are fixtures. The glass, preview card and bookmark action come from the browser.

## Sound and resolution

Write down the frame of each action and result before scoring. A quiet pickup can lead the eye to a control. Reserve the strongest chord for the result. Keep the story readable on mute. Check the encoded mix for clipping and sync.

Render at 2× with PNG intermediates for Remotion or a raw 4K frame stream for Metal. Capture at the highest available native scale and frame close shots at capture time where possible. A 4K export preserves vector lettering and fine grain but cannot recover missing detail in an enlarged recording. Use the 1080p or 4K file for reviews.

## Review

Inspect the encoded MP4 at each cut and each interaction. Check the selected tab, popup contents, pointer alignment, divider motion and final frame. Reject loading flashes, doubled cursors, missing glass, clipped labels and transitions that cover the action. Check typography at half size.

## Evolving the system

Start every film from a shared template. The Remotion templates and the painted Metal renderer share the palette, frame radius, canvas and font sources in `src/design/system.json`. Keep timing helpers in `src/design/motion.ts` and reusable camera or typography behavior in a component or native renderer. Keep copy, captured actions and shot timing with the film.

When a release calls for a new treatment, add it to the system in the same change. Explain the visual problem here, update the example that uses it and check a previous film at the same time. Regenerate the native title atlas after a font or caption change. Review a wide frame, a close interaction and the return to the full window. Preserve the original recording and published exports unless replacing one intentionally.

The first painted comparison uses two matching builds. The first switch at frame 238 shows separate accounts. Reframe on the same sidebar and switch at 591 to show the themed preview. The last 80 frames hold the final recorded state. Keep before and after labels below the description. Omit a comparison if both builds behave the same way.
