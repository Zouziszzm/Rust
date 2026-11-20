use std::fs::File;
use std::io::Write;
use std::path::Path;

use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui::Terminal;

use scs::protocol::Member;
use scs::session::{ChannelState, ChatLine};
use scs::tui::{draw, ChannelApp, Conversation, InputMode, Picker, PickerKind};

fn color_to_hex(color: Color) -> &'static str {
    match color {
        Color::Reset | Color::Black => "#16161e",
        Color::Red => "#f7768e",
        Color::Green => "#73daca",
        Color::Yellow => "#e0af68",
        Color::Blue => "#7aa2f7",
        Color::Magenta => "#bb9af7",
        Color::Cyan => "#7dcfff",
        Color::Gray => "#a9b1d6",
        Color::DarkGray => "#565f89",
        Color::LightRed => "#ff7a93",
        Color::LightGreen => "#9ece6a",
        Color::LightYellow => "#e0af68",
        Color::LightBlue => "#89ddff",
        Color::LightMagenta => "#d5acfc",
        Color::LightCyan => "#b4f9f8",
        Color::White => "#c0caf5",
        Color::Rgb(..) => "#c0caf5",
        Color::Indexed(..) => "#7dcfff",
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn render_screen_to_svg(
    terminal: &Terminal<TestBackend>,
    title: &str,
    output_path: &Path,
) -> std::io::Result<()> {
    let width_chars = 254;
    let height_chars = 60;

    let char_w = 8.0;
    let char_h = 16.0;
    let titlebar_h = 32.0;
    let padding = 8.0;

    let term_w = width_chars as f64 * char_w;
    let term_h = height_chars as f64 * char_h;
    let total_w = term_w + (padding * 2.0);
    let total_h = term_h + titlebar_h + (padding * 2.0);

    let mut svg = String::new();
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total_w} {total_h}" width="{total_w}" height="{total_h}">
<defs>
  <style>
    .window {{ fill: #16161e; rx: 10px; ry: 10px; }}
    .titlebar {{ fill: #1f2335; }}
    .title-text {{ fill: #7aa2f7; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; font-size: 12px; font-weight: 500; text-anchor: middle; }}
    .term-text {{ font-family: "SF Mono", Menlo, Monaco, "Courier New", monospace; font-size: 13px; font-variant-ligatures: none; dominant-baseline: text-before-edge; }}
  </style>
</defs>
<rect class="window" width="{total_w}" height="{total_h}" filter="drop-shadow(0px 8px 24px rgba(0, 0, 0, 0.6))" />
<path class="titlebar" d="M 0,10 A 10,10 0 0,1 10,0 L {},0 A 10,10 0 0,1 {},10 L {},{} L 0,{} Z" />
<circle cx="20" cy="16" r="6" fill="#ff5f56" />
<circle cx="40" cy="16" r="6" fill="#ffbd2e" />
<circle cx="60" cy="16" r="6" fill="#27c93f" />
<text class="title-text" x="{}" y="20">{}</text>
"##,
        total_w - 10.0,
        total_w,
        total_w,
        titlebar_h,
        titlebar_h,
        total_w / 2.0,
        escape_xml(title)
    ));

    let buffer = terminal.backend().buffer();

    // Render background colors if not default
    for y in 0..height_chars {
        for x in 0..width_chars {
            let cell = &buffer[(x as u16, y as u16)];
            if cell.bg != Color::Reset && cell.bg != Color::Black {
                let px = padding + (x as f64 * char_w);
                let py = titlebar_h + padding + (y as f64 * char_h);
                svg.push_str(&format!(
                    r#"<rect x="{px}" y="{py}" width="{char_w}" height="{char_h}" fill="{}" />"#,
                    color_to_hex(cell.bg)
                ));
                svg.push('\n');
            }
        }
    }

    // Render text spans line by line grouping matching colors
    for y in 0..height_chars {
        let py = titlebar_h + padding + (y as f64 * char_h);
        let mut x = 0;
        while x < width_chars {
            let cell = &buffer[(x as u16, y as u16)];
            let sym = cell.symbol();
            if sym == " " || sym.is_empty() {
                x += 1;
                continue;
            }

            let fg = color_to_hex(cell.fg);
            let start_x = x;
            let mut span_text = sym.to_string();
            x += 1;

            while x < width_chars {
                let next_cell = &buffer[(x as u16, y as u16)];
                let next_sym = next_cell.symbol();
                if next_sym == " " || next_sym.is_empty() {
                    break;
                }
                if color_to_hex(next_cell.fg) != fg {
                    break;
                }
                span_text.push_str(next_sym);
                x += 1;
            }

            let px = padding + (start_x as f64 * char_w);
            svg.push_str(&format!(
                r#"<text class="term-text" x="{px}" y="{py}" fill="{fg}">{}</text>"#,
                escape_xml(&span_text)
            ));
            svg.push('\n');
        }
    }

    svg.push_str("</svg>\n");

    let mut file = File::create(output_path)?;
    file.write_all(svg.as_bytes())?;
    Ok(())
}

fn dump_screen_json(
    terminal: &Terminal<TestBackend>,
    output_path: &Path,
) -> std::io::Result<()> {
    let width_chars = 254;
    let height_chars = 60;
    let buffer = terminal.backend().buffer();

    let mut lines = Vec::new();
    for y in 0..height_chars {
        let mut row = Vec::new();
        for x in 0..width_chars {
            let cell = &buffer[(x as u16, y as u16)];
            let sym = cell.symbol().replace('"', "\\\"").replace('\\', "\\\\");
            let fg = color_to_hex(cell.fg);
            let bg = color_to_hex(cell.bg);
            row.push(format!(
                r#"{{"s":"{sym}","fg":"{fg}","bg":"{bg}"}}"#
            ));
        }
        lines.push(format!("[{}]", row.join(",")));
    }
    let json = format!("{{\"w\":254,\"h\":60,\"grid\":[{}]}}", lines.join(","));
    let mut file = File::create(output_path)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}

fn base_app() -> ChannelApp {
    let state = ChannelState {
        code: "S8UDWF".into(),
        members: vec![
            Member {
                name: "Farhaankhan".into(),
            },
            Member {
                name: "Malik".into(),
            },
        ],
        my_name: "Farhaankhan".into(),
        save_chat: false,
        creator: "Farhaankhan".into(),
    };
    ChannelApp::new(state)
}

fn main() -> anyhow::Result<()> {
    let out_dir = std::path::PathBuf::from(
        std::env::var("SCREEN_OUT_DIR").unwrap_or_else(|_| ".".into()),
    );
    std::fs::create_dir_all(&out_dir)?;

    let title = "s-c-s — cargo run — ~/D/p/R/s-c-s — s-c-s — 254×60";

    // Screen 1: Main Channel View (#S8UDWF)
    {
        let mut app = base_app();
        app.open_dms = vec!["Malik".into()];
        app.active_conv = Conversation::Channel;
        app.messages = vec![
            ChatLine::System("Joined channel S8UDWF — share the code so others can join".into()),
            ChatLine::Channel {
                from: "Malik".into(),
                text: "hey Farhaankhan! Can you see the new channel updates?".into(),
            },
            ChatLine::Channel {
                from: "Farhaankhan".into(),
                text: "yes it works great! tabs, separate DMs, and custom channel codes are all live now.".into(),
            },
            ChatLine::Channel {
                from: "Malik".into(),
                text: "awesome, let me test sending a private direct message to you.".into(),
            },
        ];
        app.status = "Channel #S8UDWF".into();

        let backend = TestBackend::new(254, 60);
        let mut term = Terminal::new(backend)?;
        term.draw(|f| draw(f, &app))?;

        render_screen_to_svg(&term, title, &out_dir.join("screen1_channel.svg"))?;
        dump_screen_json(&term, &out_dir.join("screen1_channel.json"))?;
        println!("Rendered Screen 1: Main Channel View");
    }

    // Screen 2: Dedicated DM Tab (@Malik) matching user's uploaded screenshot
    {
        let mut app = base_app();
        app.open_dms = vec!["Malik".into()];
        app.active_conv = Conversation::Dm("Malik".into());
        app.messages = vec![
            ChatLine::DmReceived {
                from: "Malik".into(),
                text: "hey this is not me is it ?".into(),
            },
            ChatLine::DmSent {
                to: "Malik".into(),
                text: "so is it working now ?".into(),
            },
            ChatLine::DmSent {
                to: "Malik".into(),
                text: "i was thinking os something to use ?".into(),
            },
            ChatLine::DmReceived {
                from: "Malik".into(),
                text: "i will later on see i".into(),
            },
        ];
        app.status = "DM sent".into();

        let backend = TestBackend::new(254, 60);
        let mut term = Terminal::new(backend)?;
        term.draw(|f| draw(f, &app))?;

        render_screen_to_svg(&term, title, &out_dir.join("screen2_dm_tab.svg"))?;
        dump_screen_json(&term, &out_dir.join("screen2_dm_tab.json"))?;
        println!("Rendered Screen 2: Dedicated DM Tab");
    }

    // Screen 3: /dm Autocomplete Popup (/dm f -> Farhaankhan)
    {
        let state = ChannelState {
            code: "S8UDWF".into(),
            members: vec![
                Member {
                    name: "Farhaankhan".into(),
                },
                Member {
                    name: "Malik".into(),
                },
            ],
            my_name: "Malik".into(),
            save_chat: false,
            creator: "Farhaankhan".into(),
        };
        let mut app = ChannelApp::new(state);
        app.open_dms = vec![];
        app.active_conv = Conversation::Channel;
        app.input = "/dm f".into();
        app.cursor = 5;
        app.dm_autocomplete_idx = 0;
        app.status = "Tab complete name  Enter chat  Up/Down select  Esc cancel".into();

        let backend = TestBackend::new(254, 60);
        let mut term = Terminal::new(backend)?;
        term.draw(|f| draw(f, &app))?;

        render_screen_to_svg(&term, title, &out_dir.join("screen3_dm_autocomplete.svg"))?;
        dump_screen_json(&term, &out_dir.join("screen3_dm_autocomplete.json"))?;
        println!("Rendered Screen 3: Autocomplete Popup");
    }

    // Screen 4: Searchable Member Picker Modal (Search: malik)
    {
        let mut app = base_app();
        app.open_dms = vec!["Malik".into()];
        app.active_conv = Conversation::Channel;
        let mut picker = Picker::new(
            PickerKind::DmRecipient,
            "Direct message — Search or Tab/Enter to select".into(),
            vec!["Malik".into(), "DevTeam".into(), "Sarah".into()],
        );
        picker.filter = "malik".into();
        picker.selected = 0;
        app.picker = Some(picker);
        app.status = "Type to search  Tab/Arrows navigate  Enter select  Esc cancel".into();

        let backend = TestBackend::new(254, 60);
        let mut term = Terminal::new(backend)?;
        term.draw(|f| draw(f, &app))?;

        render_screen_to_svg(&term, title, &out_dir.join("screen4_search_picker.svg"))?;
        dump_screen_json(&term, &out_dir.join("screen4_search_picker.json"))?;
        println!("Rendered Screen 4: Searchable Member Picker");
    }

    Ok(())
}
