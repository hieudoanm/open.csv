# assets/

Canonical branding sources for OpenCSV.

## Layout

```text
assets/
├── branding/
│   ├── svg/    # canonical SVG sources — edit these, never the PNGs
│   └── png/    # generated PNG renders (assets/svg-to-png.sh)
├── svg-to-png.sh   # every */svg/*.svg → sibling */png/*.png (rsvg-convert)
└── sync-assets.sh  # branding → packages/landing/public/ (rsvg-convert + magick)
```

## Workflow

1. Edit SVGs under `branding/svg/` — `logo.svg`, `og.svg`, `square.svg`,
   `favicon.svg`.
2. `./assets/svg-to-png.sh` — regenerate `branding/png/` previews.
3. `./assets/sync-assets.sh` — copy SVGs into `packages/landing/public/`
   and re-render `logo.png` (512×512), `og.png` (1200×630), and
   `favicon.ico` (16/32/48/256 via ImageMagick).

Requires `brew install librsvg imagemagick` on macOS.

## Palette

- Teal `#14B8A6` mark background + dark `#181A20` `PiMapTrifold` glyph
  (react-icons/pi)
- Dark `#1B1E26`/`#14161B` OG background with `#E6E8ED` text
