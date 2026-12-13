# AGENTS.md — landing

Next.js static-export marketing site + browser editors → GitHub Pages.

## Layout

- `src/app/` — routes: `/` (home), `/downloads`, `/editors`,
  `/editors/lite`, `/editors/full`; plus sitemap.ts, robots, error pages
- `src/components/` — `atoms/`, `molecules/` (shared Navbar/Hero/Features/
  CTA/Footer/Terminal/ThemeToggle), `organisms/`, `editors/csv/`
  (the spreadsheet editors ported from omni — see below)
- `src/hooks/`, `src/lib/`, `src/data/editors/csv/` — editor logic/data
- `public/` — favicon, logo, og images, robots.txt

## CSV/SQLite editors (ported from omni)

- `/editors/lite` → `LiteSheet` (single-grid CSV/TSV editor)
- `/editors/full` → `Sheet` (multi-sheet workbook)
- Code lives under `src/{components,hooks,lib,data}/editors/csv/`; imports
  use the `@/` alias. Heavy spreadsheet deps (xlsx, handsontable-free
  custom grid, etc.) are in this package only.

## Conventions

- `output: "export"` stays in `next.config.ts`; `basePath` is `/open.csv`
  in production (`NEXT_PUBLIC_BASE_PATH` for local dev override).
- DaisyUI themes: `open-csv-light` / `open-csv-dark`.
- Shared molecules are shared across the user's landing repos — treat as
  read-only unless deliberately updating the set.
- No server features, API routes, or client data fetching.

## Validation

`pnpm typecheck && pnpm lint && pnpm test && pnpm build` —
build must produce `out/` containing the `/editors*` routes.
