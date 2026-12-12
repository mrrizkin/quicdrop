# Store assets

Listing text, the store icon and the app privacy answers for Google Play and the App Store.

| File | Purpose |
| --- | --- |
| `play-listing.md` | Play Console listing text, categorisation, graphics checklist, data safety answers. |
| `app-store-listing.md` | App Store Connect listing text, keywords, review notes. |
| `privacy.md` | Privacy policy text; must be published at a public URL before either submission. |
| `icon-512.png` | 512×512 listing icon for Play. Both stores take the 1024×1024 icon from `apps/mobile/assets/icon.png`. |
| `feature-graphic.png` | 1024×500 Play feature graphic, rendered with the icon by `scripts/render-icons.py`. |

Before the first submission, two things outside this repository have to exist:

- A public URL for the privacy policy (for example GitHub Pages rendering `privacy.md`).
- A support contact. The listings point at the issue tracker until a mailbox exists.

Screenshots are captured from a real device; `TODO.md` tracks that step.
