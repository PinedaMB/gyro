# Gyro Landing Page

Static bilingual (ES/EN) promotional site for **Gyro**, deployed via GitHub Pages from `site/`.

## Adding mobile screenshots

Drop up to 3 Android screenshots into `site/assets/mobile/` with these exact names — the page detects and displays them automatically with zero code edits:

- `site/assets/mobile/mobile-player.png` — Now Playing / animated cover screen
- `site/assets/mobile/mobile-artist.png` — Artist page hero
- `site/assets/mobile/mobile-party.png` — Mobile Party Mode lyrics

## Local preview

```bash
python3 -m http.server 8080 --directory site
```

Then open `http://localhost:8080`.
