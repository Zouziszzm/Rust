---
title: About
date: 2026-11-20
description: What is s-s-generator and why does it exist?
---

## What is s-s-generator?

**s-s-generator** (ssg) is a minimal static site generator written entirely in Rust. It was built as a learning project to explore systems programming, file I/O, and CLI design — and ended up being genuinely useful.

The philosophy is simple: **no magic, no config files, no plugins**. Just markdown in, HTML out.

## How it works

```
content/            ← your Markdown files live here
  index.md
  about.md
  posts/
    hello.md

templates/           ← HTML layout files with {{placeholders}}
  default.html

dist/                ← generated output (run `ssg build`)
  index.html
  about.html
  posts/
    hello.html
  style.css
```

Each `.md` file is processed through three steps:

1. **Parse front-matter** — YAML block between `---` delimiters is extracted
2. **Render Markdown** — converted to HTML via `pulldown-cmark`
3. **Apply template** — `{{title}}`, `{{date}}`, `{{content}}` placeholders are filled in

## Front-matter fields

| Field | Type | Description |
|---|---|---|
| `title` | string | Page title shown in `<title>` and `<h1>` |
| `date` | string | Publication date (e.g. `2026-11-20`) |
| `description` | string | Used in `<meta name="description">` |
| `template` | string | Override the default template for this page |

## Built with

- **[pulldown-cmark](https://crates.io/crates/pulldown-cmark)** — fast Markdown parser
- **[clap](https://crates.io/crates/clap)** — CLI argument parsing
- **[serde](https://crates.io/crates/serde) + serde_yaml** — front-matter deserialization
- **[walkdir](https://crates.io/crates/walkdir)** — recursive directory traversal
- **std only** for the dev server — zero extra dependencies

## Why Rust?

Speed, correctness, and the joy of writing it. A site with 500 pages builds in under 100ms.
