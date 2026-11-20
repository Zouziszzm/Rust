---
projects:
  - id: s-c-s
    folder: s-c-s
    name: Simple Channel Chat
    show: true
    featured: true
    description: Channel-based TCP chat CLI with multi-tab conversations, real-time /dm autocomplete, member search, and stable color-coded nicknames.
  - id: odot
    folder: odot
    name: odot
    show: false
    featured: false
    description: Todo app with a Rust API, Next.js frontend, and Postgres.
  - id: op-exence
    folder: op-exence
    name: op-exence
    show: false
    featured: false
    description: Expense tracker with a Rust API, Java/Spring frontend, and Postgres. Supports categories, shops, and monthly summaries.
  - id: m-search
    folder: m-search
    name: m-search
    show: false
    featured: false
    description: Multi-threaded file search tool and library with CLI and reusable Rust API.
  - id: rate-limiter
    folder: rate-limiter
    name: rate-limiter
    show: false
    featured: false
    description: Std-only token-bucket rate limiter library with sync and thread-safe APIs (std-only-rate-limiter on crates.io).
  - id: s-s-generator
    folder: s-s-generator
    name: s-s-generator
    show: true
    featured: true
    description: Static Site Generator with markdown input, YAML front-matter, and HTML templates.
---

# Rust

A collection of Rust projects. Projects marked with `show: true` are synchronized into the portfolio application.

## Projects

| Project | Folder | Show | Stack | Description |
| :--- | :--- | :---: | :--- | :--- |
| **[s-c-s](./s-c-s/)** | `s-c-s` | `true` | Rust, ratatui, crossbeam, TCP | Simple Channel Chat — multi-tab CLI chat, real-time `/dm` autocomplete & member search. |
| **[odot](./odot/)** | `odot` | `false` | Rust, Next.js, PostgreSQL | Todo app with Rust API, Next.js UI, and Postgres. |
| **[op-exence](./op-exence/)** | `op-exence` | `false` | Rust, Java, Spring, Postgres | Expense tracker with a Rust API and Java/Spring frontend. |
| **[m-search](./m-search/)** | `m-search` | `false` | Rust, regex, glob | Multi-threaded file search tool and library. |
| **[rate-limiter](./rate-limiter/)** | `rate-limiter` | `false` | Rust (`std` only) | Std-only token-bucket rate limiter library (`std-only-rate-limiter` on crates.io). |
| **[s-s-generator](./s-s-generator/)** | `s-s-generator` | `true` | Rust | Static Site Generator — markdown input, YAML front-matter, and HTML templates. |

---

### [s-c-s](./s-c-s/)
- **show:** `true`
- **Description:** Simple Channel Chat — channel-based TCP chat CLI with multi-tab conversations, real-time `/dm` autocomplete, member search, and stable color-coded nicknames.

### [odot](./odot/)
- **show:** `false`
- **Description:** Todo app with a Rust API, Next.js frontend, and Postgres.

### [op-exence](./op-exence/)
- **show:** `false`
- **Description:** Expense tracker with a Rust API, Java/Spring frontend, and Postgres. Supports categories, shops, and monthly summaries.

### [m-search](./m-search/)
- **show:** `false`
- **Description:** Multi-threaded file search tool and library. Searches file names (glob) and file contents (regex) in parallel, with a CLI and reusable Rust API.

### [rate-limiter](./rate-limiter/)
- **show:** `false`
- **Description:** Std-only token-bucket rate limiter library with sync and thread-safe APIs (`std-only-rate-limiter` on crates.io).

### [s-s-generator](./s-s-generator/)
- **show:** `true`
- **Description:** Static Site Generator — markdown input, YAML front-matter, HTML templates, and recursive content directory builds.
