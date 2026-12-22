---
title: Static Site Generator
subtext: Fast, zero-dependency static site generator with Markdown, YAML front-matter, HTML templates, and a built-in dev server.
order: 4
portfolioMode: summary
date: Jun 2026
stack: [Rust, pulldown-cmark, serde, clap]
extent: [Develop]
contribution: Solo Developer
category: Personal
images:
  - https://raw.githubusercontent.com/Zouziszzm/Rust/main/s-s-generator/screenshots/01-home-page.png
  - https://raw.githubusercontent.com/Zouziszzm/Rust/main/s-s-generator/screenshots/02-about-page.png
---

# s-s-generator

## Portfolio

**s-s-generator** is a lightweight, zero-dependency static site generator written in Rust. You write content as Markdown files with YAML front-matter, define HTML layout templates with simple `{{placeholders}}`, and it recursively walks your content tree to emit a ready-to-deploy static website into `dist/`.

The pipeline is deliberately transparent and fast: parse front-matter with `serde_yaml`, render Markdown into HTML with `pulldown-cmark`, inject variables (`{{title}}`, `{{date}}`, `{{description}}`, `{{content}}`) into HTML templates, and copy static assets like CSS automatically. Any unused placeholders are automatically cleaned up, and pages can override their layout via a `template:` front-matter field.

In addition to full site builds with coloured progress logging and build timing, it includes an `init` command to scaffold fresh projects and a built-in HTTP dev server (`ssg serve`) implemented using `std` only to instantly preview pages in the browser.

### Features

- **Markdown First**: GFM tables, code blocks, lists, blockquotes, and headings parsed directly via `pulldown-cmark`.
- **YAML Front-Matter**: Configurable metadata (`title`, `date`, `description`, `template`) parsed cleanly at the top of every page.
- **HTML Layout Templates**: Flexible `{{placeholder}}` templating with support for per-page template overrides and automatic cleanup of unfilled tokens.
- **Recursive Directory Builds**: Nested content structures (`content/posts/hello.md` → `dist/posts/hello.html`) are preserved seamlessly.
- **Built-in Local HTTP Server**: Zero-dependency `ssg serve` command to instantly preview your site locally on `http://localhost:3000`.
- **Project Scaffolding**: `ssg init <dir>` creates a fully configured starter project with templates, styles, and sample content.
- **Asset Pipeline**: Non-markdown files (CSS, images, fonts) are copied into `dist/` automatically.

### Usage

Install globally or run via Cargo:

```bash
cargo install --path .
```

Scaffold a new project:

```bash
ssg init my-site
cd my-site
```

Build the static site:

```bash
# Build into dist/
ssg build

# Clean build (wipes dist/ first)
ssg build --clean
```

Preview locally:

```bash
# Serves dist/ on http://localhost:3000
ssg serve

# Specify custom port or directory
ssg serve --port 8080 --dir dist
```

### CLI Reference

```
ssg <COMMAND>

Commands:
  build  Build HTML from Markdown content
  init   Scaffold a new site project with example content and a template
  serve  Serve the output directory on a local HTTP port for previewing
  help   Print this message or the help of the given subcommand(s)
```

## Development

```bash
cargo build
cargo test
```

## Stack

- **Rust** (edition 2021)
- **pulldown-cmark** — Markdown to HTML parser
- **serde + serde_yaml** — Front-matter parsing
- **walkdir** — Recursive directory traversal
- **clap** — Declarative CLI parser
- **anyhow** — Error handling

<!-- portfolio-jp
**s-s-generator**（Static Site Generator）は、Rustで構築された高速な静的サイトジェネレーターです。MarkdownコンテンツとテンプレートからクリーンなHTMLページを生成し、ローカルプレビューやシンプルなデプロイに対応しています。
-->
