use std::path::Path;

use anyhow::{bail, Context, Result};

use crate::color::Paint;

const DEFAULT_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="description" content="{{description}}">
  <title>{{title}}</title>
  <link rel="stylesheet" href="/style.css">
</head>
<body>
  <header>
    <h1>{{title}}</h1>
    <p class="date">{{date}}</p>
  </header>
  <main>
    {{content}}
  </main>
  <footer>
    <p>Built with <a href="https://github.com/static-s/s-s-generator">s-s-generator</a></p>
  </footer>
</body>
</html>
"#;

const DEFAULT_CSS: &str = r#"*, *::before, *::after { box-sizing: border-box; }

body {
  font-family: system-ui, -apple-system, sans-serif;
  line-height: 1.7;
  max-width: 44rem;
  margin: 2rem auto;
  padding: 0 1.25rem;
  color: #1a1a1a;
  background: #fff;
}

a { color: #0070f3; text-decoration: none; }
a:hover { text-decoration: underline; }

header {
  border-bottom: 1px solid #e5e5e5;
  margin-bottom: 2rem;
  padding-bottom: 0.5rem;
}

header h1 { margin: 0 0 0.25rem; font-size: 2rem; }

.date { color: #888; font-size: 0.875rem; margin: 0; }

article h1, article h2, article h3 { margin-top: 1.75rem; }
article pre {
  background: #f6f8fa;
  border: 1px solid #e1e4e8;
  border-radius: 6px;
  padding: 1rem;
  overflow-x: auto;
  font-size: 0.9rem;
}
article code {
  background: #f0f0f0;
  padding: 0.15em 0.35em;
  border-radius: 3px;
  font-size: 0.9em;
}
article pre code { background: none; padding: 0; }

footer {
  border-top: 1px solid #e5e5e5;
  margin-top: 3rem;
  padding-top: 1rem;
  font-size: 0.85rem;
  color: #888;
  text-align: center;
}
"#;

const INDEX_MD: &str = r#"---
title: Home
date: 2026-01-01
description: Welcome to my site
---

# Welcome

This site was built with **s-s-generator**.

- Write pages in Markdown
- Add front-matter for title, date, and description
- Customise `templates/default.html` and `content/style.css`

## Getting started

```
ssg build        # build into dist/
ssg serve        # preview on http://localhost:3000
```
"#;

const HELLO_MD: &str = r#"---
title: Hello World
date: 2026-01-02
description: My first post
---

# Hello World

This is a post inside `content/posts/`.

You can link back to the [home page](/).

```rust
fn main() {
    println!("Hello from s-s-generator!");
}
```
"#;

pub fn init_project(dir: &Path) -> Result<()> {
    if dir.exists() {
        bail!(
            "directory {} already exists — choose a different name or delete it first",
            dir.display()
        );
    }

    let content = dir.join("content");
    let posts = content.join("posts");
    let templates = dir.join("templates");

    for d in [&content, &posts, &templates] {
        std::fs::create_dir_all(d)
            .with_context(|| format!("failed to create {}", d.display()))?;
    }

    let files: &[(&std::path::Path, &str)] = &[
        (templates.as_path(), DEFAULT_TEMPLATE),
        (content.as_path(), DEFAULT_CSS),
        (content.as_path(), INDEX_MD),
        (posts.as_path(), HELLO_MD),
    ];

    // Write each file individually using its natural name
    write_named(&templates.join("default.html"), DEFAULT_TEMPLATE)?;
    write_named(&content.join("style.css"), DEFAULT_CSS)?;
    write_named(&content.join("index.md"), INDEX_MD)?;
    write_named(&posts.join("hello.md"), HELLO_MD)?;
    let _ = files; // silence unused warning

    // .gitignore
    let gitignore = dir.join(".gitignore");
    std::fs::write(&gitignore, "/dist/\n/target/\n")
        .with_context(|| format!("failed to write {}", gitignore.display()))?;
    eprintln!("  {} {}", "create".green().bold(), gitignore.display());

    Ok(())
}

fn write_named(path: &Path, body: &str) -> Result<()> {
    std::fs::write(path, body)
        .with_context(|| format!("failed to write {}", path.display()))?;
    eprintln!("  {} {}", "create".green().bold(), path.display());
    Ok(())
}
