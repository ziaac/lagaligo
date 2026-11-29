# Repository structure

Agents must place every file by these rules.

| Folder | Purpose |
|---|---|
| `codes/` | All application code. One subfolder per environment: `codes/engine` (Rust library), `codes/backend` (Rust service), `codes/frontend` (React Router). |
| `resources/` | Prepared materials supplied by the owner (data, audio, glyphs, fonts, lexicon). Read only for agents. Do not recreate, re-extract, or edit them. |
| `scripts/` | Scripts written by agents that are not part of the app itself (test runners, checks, helpers). Existing `data-prep`, `dictionary-extract`, `book-ocr` belong to the prepared materials. Do not change them. |
| `docs/` | Documents agents write: plans, `versions.md`, notes. Existing `docs/data/` is the owner's data documentation. |
| `agents/` | Agent memory: rules learned, pitfalls, best-practice findings. |
| `assets/` | Media: logos, images, diagrams (SVG source and PNG export). |
| `credentials/` | Secrets. Ignored by git. Never read, list, or print. |
| `.kiro/` | Steering, specs, hooks. Must stay in git. Never add it to `.gitignore`. |

## Planned layout inside `codes/`

```
codes/
  engine/      Rust crate "lagaligo-engine" (library, no I/O)
    src/  tests/
    Cargo.toml
  backend/     Rust service "backrust" (depends on engine by path)
    src/  migrations/  src/bin/import_lexicon.rs
    Dockerfile
  frontend/    React Router app "frontrouter"
    app/  app/i18n/en.json  app/i18n/id.json
    Dockerfile
docker-compose.yml     (repo root)
.env.example           (repo root)
.dockerignore          (repo root)
```

Dockerfiles use the repository root as the build context because the backend needs `codes/engine` and the lexicon file under `resources/`. Dokploy settings: Dockerfile path `codes/backend/Dockerfile`, context path `.`.

## Placement rules

- Before adding a CSS class, component, or file name, search whether the name already exists.
- Large raw data stays outside the repo (`E:\pre-project`). Never copy bulk data in. `*.pdf` and `*.m4a` are ignored.
- Check `git ls-files` before the first push and before building images.
- Diagrams are images, not text diagrams: SVG source plus PNG export in `assets/`, placed in the README with alt text.
