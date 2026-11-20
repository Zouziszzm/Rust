use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

use anyhow::{Context, Result};

use crate::color::Paint;

/// Start a blocking HTTP server that serves static files from `root`.
pub fn serve(root: &Path, port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr)
        .with_context(|| format!("failed to bind to {addr}"))?;

    eprintln!(
        "\n  {} http://localhost:{port}  (serving {})",
        "Listening on".green().bold(),
        root.display()
    );
    eprintln!("  Press {} to stop.\n", "Ctrl+C".yellow());

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let root = root.to_path_buf();
                thread::spawn(move || {
                    if let Err(e) = handle(stream, &root) {
                        eprintln!("  {} {e}", "warn".yellow());
                    }
                });
            }
            Err(e) => eprintln!("  {} accept error: {e}", "warn".yellow()),
        }
    }

    Ok(())
}

fn handle(mut stream: TcpStream, root: &Path) -> Result<()> {
    let buf = BufReader::new(&stream);
    let request_line = buf
        .lines()
        .next()
        .context("empty request")??;

    // Parse: "GET /path HTTP/1.1"
    let mut parts = request_line.splitn(3, ' ');
    let _method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");

    // Strip query string
    let url_path = raw_path.split('?').next().unwrap_or("/");

    let file_path = resolve_path(root, url_path);
    respond(&mut stream, &file_path)?;

    eprintln!(
        "  {} {}",
        "GET".dimmed(),
        url_path.cyan(),
    );

    Ok(())
}

fn resolve_path(root: &Path, url_path: &str) -> PathBuf {
    // Sanitise: strip leading slash
    let rel = url_path.trim_start_matches('/');
    let candidate = root.join(rel);

    // If it's a directory, try index.html inside it
    if candidate.is_dir() {
        let index = candidate.join("index.html");
        if index.exists() {
            return index;
        }
    }

    // If path has no extension, try appending .html
    if candidate.extension().is_none() {
        let with_ext = candidate.with_extension("html");
        if with_ext.exists() {
            return with_ext;
        }
    }

    candidate
}

fn respond(stream: &mut TcpStream, path: &Path) -> Result<()> {
    if !path.exists() || !path.is_file() {
        let body = format!(
            "<!DOCTYPE html><h1>404 Not Found</h1><p><code>{}</code> does not exist.</p>",
            path.display()
        );
        let response = format!(
            "HTTP/1.1 404 Not Found\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(response.as_bytes())?;
        return Ok(());
    }

    let content = std::fs::read(path)
        .with_context(|| format!("failed to read {}", path.display()))?;

    let mime = mime_type(path);
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\r\n",
        content.len()
    );

    stream.write_all(header.as_bytes())?;
    stream.write_all(&content)?;
    Ok(())
}

fn mime_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css")  => "text/css; charset=utf-8",
        Some("js")   => "application/javascript",
        Some("json") => "application/json",
        Some("png")  => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif")  => "image/gif",
        Some("svg")  => "image/svg+xml",
        Some("ico")  => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2")=> "font/woff2",
        Some("txt")  => "text/plain; charset=utf-8",
        _            => "application/octet-stream",
    }
}
