---
title: Markdown Showcase
date: 2026-11-20
description: A showcase of all the Markdown features supported by s-s-generator
---

This page demonstrates every Markdown feature that s-s-generator can render. Write any of this in your `.md` files and it just works.

---

## Headings

# Heading 1
## Heading 2
### Heading 3

---

## Text formatting

Regular paragraph text with **bold**, *italic*, ~~strikethrough~~, and `inline code`.

You can also combine them: ***bold and italic***, or `code with **bold** inside` (the bold is treated as literal inside code).

---

## Blockquotes

> s-s-generator is fast, simple, and written in Rust.
> There's no config file and no magic — just markdown in, HTML out.

---

## Lists

### Unordered

- Markdown input files
- YAML front-matter support
- Recursive directory builds
- Zero-dependency dev server
  - Serves any static file
  - Auto-detects MIME type

### Ordered

1. Write markdown in `content/`
2. Run `ssg build`
3. Preview with `ssg serve`
4. Deploy the `dist/` folder anywhere

---

## Code blocks

### Rust

```rust
use anyhow::Result;

fn main() -> Result<()> {
    let count = ssg::build_site(
        "content".as_ref(),
        "dist".as_ref(),
        "templates/default.html".as_ref(),
        "content".as_ref(),
    )?;
    println!("Built {count} pages!");
    Ok(())
}
```

### Shell

```bash
# Scaffold → build → preview in one go
ssg init my-site && cd my-site && ssg build && ssg serve
```

### YAML front-matter

```yaml
---
title: My Page
date: 2026-11-20
description: A short description for search engines
template: post.html
---
```

### HTML template

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <title>{{title}} · My Site</title>
  <meta name="description" content="{{description}}">
</head>
<body>
  <h1>{{title}}</h1>
  <p class="date">{{date}}</p>
  {{content}}
</body>
</html>
```

---

## Tables

| Feature | Supported | Notes |
|---|:---:|---|
| Headings (h1–h6) | ✅ | |
| Bold / italic | ✅ | |
| Strikethrough | ✅ | |
| Inline code | ✅ | |
| Fenced code blocks | ✅ | Syntax highlighting via CSS |
| Blockquotes | ✅ | |
| Unordered lists | ✅ | Nesting supported |
| Ordered lists | ✅ | |
| Tables | ✅ | GFM style |
| Horizontal rules | ✅ | `---` |
| Links | ✅ | |
| Images | ✅ | |
| Task lists | ✅ | |

---

## Task list

- [x] Parse YAML front-matter
- [x] Render Markdown to HTML
- [x] Apply HTML templates
- [x] Copy static assets
- [x] Recursive directory builds
- [x] Dev server (`ssg serve`)
- [x] Project scaffolding (`ssg init`)
- [ ] Watch mode (file watcher)
- [ ] RSS feed generation

---

## Links

- [Getting Started Guide](/posts/getting-started.html)
- [About s-s-generator](/about.html)
- [GitHub](https://github.com)

---

## Horizontal rules

Use `---` on its own line to create a thematic break between sections.

---

That's everything. All of this came from a single `.md` file — no JavaScript, no build plugins, no config files.
