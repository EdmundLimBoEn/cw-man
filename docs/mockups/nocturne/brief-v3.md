# CW MAN nocturne refinement (round 3) — brief

Edmund looked at the four round 2 designs and picked **nocturne** ("Refine nocturne", 24 Dec, 8:39am SGT). Refine that one design only. This is still mockup work, not the app build.

## Files
- Start from the copy at /tmp/cw-man-mockups-v3/nocturne/index.html (copied from /tmp/cw-man-mockups-v2/nocturne/).
- Round 2 nocturne screenshots for reference: /tmp/cw-man-mockups-v3/round2-nocturne/*.png
- Do NOT modify anything under /tmp/cw-man-mockups-v2/ (round 2 stays untouched).
- Round 2 brief and plan for content conventions: /tmp/cw-man-mockups-v2/brief.md and /tmp/cw-man-mockups-v2/reference/plan.md
- Work in /tmp/cw-man-mockups-v3/nocturne/. Deliver index.html plus these eight PNGs there:
  ios-practice.png, ios-qso-receiving.png, ios-qso-checked.png, ios-qso-sending.png,
  desktop-trainer.png, desktop-qso-receiving.png, desktop-qso-checked.png, desktop-qso-sending.png
  Same sizes as round 2: iPhone 393x852 @2x, desktop 1440x900 @2x. Hashes select the screen as in round 2 (#ios-practice etc.).
- Single self-contained HTML, inline CSS/JS, no external assets, no git, no deploy, no publishing.
- Regular speed. If you delegate, you may use sub-agents, but this is one design.

## Keep what he picked
Near-black audio-player feel, the quiet periwinkle accent, bare ring keys, the time ruler, and mistakes shown as aligned Yours/Sent lines.

## Change
1. Add a number row 1-0 to the decode keyboard on iPhone and desktop, with the same ring states (new, learning, mastered, locked). It should still feel like an iPhone keyboard, with comfortable tap targets at iPhone width and nothing clipped.
2. Redesign desktop for its width, for both the trainer and the QSO screens. At the moment it is the phone layout centred. Physical keyboard typing is the main input there.
3. Make the QSO flow clear at a glance: receiving (he types what he hears, bot text hidden), checked (his mistakes are easy to spot without relying on colour alone), sending (his turn, with what to send and the keying control obvious). Keep the POTA sample contact (K0EDL working VK3ALT/P, activator Pete at AU-0123; the sample copy with mistakes is K0EDL DE VK3AIT/P UR 597 579 IN AU-0123 NAME PETE BK; his reply R TU UR 559 559 NAME EDMUND BK).
4. General polish: type hierarchy, spacing, contrast of small grey text on near-black, and easy-to-read ring states.

## Taste, still in force
Round 1 complaint: too neon, all alike and LLM-looking. No glows, no gradients for decoration, no red or orange anywhere including error states, no cards on cards, no placeholder boxes, no raw tokens or filler text; generous spacing, elegant type. iOS stays close to native iOS 26/27. UI wording is readable placeholder text he will rewrite.

## Check before finishing
Render all eight screens, look at each image, click through the number keys and letter keys in practice (correct, wrong, locked), and the receive/check/send flow on iPhone and desktop including typing on the physical keyboard and Enter to check. Check for overflow and clipped text. Fix what you find.
Finish with a short list of what changed and anything you were unsure about.
