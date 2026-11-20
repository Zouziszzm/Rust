---
title: s-s-generator
description: A fast, zero-dependency static site generator written in Rust
template: home.html
---

<div class="hero">
  <span class="hero-badge">Written in Rust 🦀</span>
  <h1>Turn Markdown into a <span>beautiful website</span></h1>
  <p>s-s-generator converts Markdown files into fast, clean HTML pages. No JavaScript, no config files — just write and build.</p>
  <div class="btn-row">
    <a class="btn btn-primary" href="/posts/getting-started.html">Get Started →</a>
    <a class="btn btn-outline" href="/posts/showcase.html">See Features</a>
  </div>
</div>

<div class="terminal">
  <div><span class="prompt">$</span> ssg init my-site <span class="comment"># scaffold a new project</span></div>
  <div><span class="prompt">$</span> cd my-site && ssg build</div>
  <div class="out">  [1/3] content/index.md → dist/index.html</div>
  <div class="out">  [2/3] content/about.md → dist/about.html</div>
  <div class="out">  [3/3] content/posts/hello.md → dist/posts/hello.html</div>
  <div class="out">  Done! 3 page(s) in 0.004s → dist</div>
  <div style="margin-top:0.75rem"><span class="prompt">$</span> ssg serve <span class="comment"># preview at localhost:3000</span></div>
</div>

<div class="features">
  <div class="feature-card">
    <div class="icon">📝</div>
    <h3>Markdown First</h3>
    <p>Write content in plain Markdown. All standard syntax is supported — headings, lists, tables, code blocks, and more.</p>
  </div>
  <div class="feature-card">
    <div class="icon">🗂️</div>
    <h3>YAML Front-Matter</h3>
    <p>Add title, date, description, and even a custom per-page template right at the top of each file.</p>
  </div>
  <div class="feature-card">
    <div class="icon">🧩</div>
    <h3>HTML Templates</h3>
    <p>Use simple <code>{{placeholder}}</code> syntax in any HTML file. No new templating language to learn.</p>
  </div>
  <div class="feature-card">
    <div class="icon">📁</div>
    <h3>Recursive Builds</h3>
    <p>Drop files in nested subdirectories — the output mirrors your content tree automatically.</p>
  </div>
  <div class="feature-card">
    <div class="icon">⚡</div>
    <h3>Blazing Fast</h3>
    <p>Written in Rust with zero runtime overhead. Builds hundreds of pages in milliseconds.</p>
  </div>
  <div class="feature-card">
    <div class="icon">🖥️</div>
    <h3>Built-in Dev Server</h3>
    <p>Run <code>ssg serve</code> and instantly preview your site locally on any port — no extra tools needed.</p>
  </div>
</div>
