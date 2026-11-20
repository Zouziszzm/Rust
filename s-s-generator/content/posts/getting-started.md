---
title: Getting Started
date: 2026-11-20
description: How to install and use s-s-generator to build your first static site
---

## Installation

Clone the repo and build with Cargo:

```bash
git clone https://github.com/you/s-s-generator
cd s-s-generator
cargo build --release
# binary is at target/release/ssg
```

Or install it into your Cargo bin path:

```bash
cargo install --path .
```

---

## Quick start

### 1. Scaffold a new project

```bash
ssg init my-site
cd my-site
```

This creates the following structure:

```
my-site/
  content/
    index.md
    style.css
    posts/
      hello.md
  templates/
    default.html
  .gitignore
```

### 2. Write some content

Open `content/index.md` — it already has YAML front-matter at the top:

```markdown
---
title: Home
date: 2026-11-20
description: Welcome to my site
---

# Welcome

Write your content here in **Markdown**.
```

### 3. Build the site

```bash
ssg build
```

Output goes to `dist/` by default. Use `--clean` to wipe it first:

```bash
ssg build --clean
```

You'll see coloured per-file progress:

```
Building content → dist
  [1/2] content/index.md → dist/index.html
  [2/2] content/posts/hello.md → dist/posts/hello.html
  asset dist/style.css

Done! 2 page(s) in 0.003s  →  dist
```

### 4. Preview locally

```bash
ssg serve
```

Open [http://localhost:3000](http://localhost:3000) in your browser. Change the port with `--port`:

```bash
ssg serve --port 8080
```

---

## CLI reference

### `ssg build`

| Flag | Default | Description |
|---|---|---|
| `--input` | `content` | Markdown source directory |
| `--output` | `dist` | HTML output directory |
| `--template` | `templates/default.html` | Default HTML template |
| `--assets` | same as `--input` | Static files to copy |
| `--clean` | — | Delete output dir before building |
| `--file` | — | Build a single file only |

### `ssg serve`

| Flag | Default | Description |
|---|---|---|
| `--dir` | `dist` | Directory to serve |
| `--port` | `3000` | Port to listen on |

### `ssg init`

```bash
ssg init <dir>
```

Scaffolds a new project in `<dir>`. Fails if the directory already exists.

---

## Customising the template

Templates are plain HTML files with `{{placeholders}}`:

```html
<!DOCTYPE html>
<html>
<head>
  <title>{{title}}</title>
  <meta name="description" content="{{description}}">
</head>
<body>
  <h1>{{title}}</h1>
  <p class="date">{{date}}</p>
  {{content}}
</body>
</html>
```

Unfilled placeholders (e.g. `{{date}}` on a page with no date) are **automatically stripped** from the output.

### Per-page templates

Add a `template:` field to any page's front-matter to use a different layout:

```markdown
---
title: My Post
template: post.html
---
```

The path is relative to your `templates/` directory.
