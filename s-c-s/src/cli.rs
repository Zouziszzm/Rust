use std::io::{self, BufRead, Write};
use std::net::TcpStream;
use std::thread;

use anyhow::{Context, Result};
use clap::Parser;
use crossbeam_channel::{unbounded, Receiver, Sender};
use inquire::{Confirm, Select, Text};
use owo_colors::OwoColorize;

use crate::protocol::{
    decode_server, encode_client, ClientMessage, ServerMessage,
};
use crate::session::{validate_nickname, ChannelState, SessionEnd};
use crate::style::{paint_channel_code, paint_error, paint_member, paint_success};
use crate::tui;
use crate::{normalize_addr, DEFAULT_ADDR};

#[derive(Parser, Debug)]
#[command(
    name = "s-c-s",
    about = "Simple channel-based terminal chat",
    version,
    long_about = "A fast, lightweight, keyboard-driven terminal chat app for channels and direct messaging."
)]
pub struct Cli {
    /// Server address (defaults to 127.0.0.1:8080)
    #[arg(short, long)]
    pub server: Option<String>,

    /// Nickname to use (e.g. alice, farhaan_2)
    #[arg(short, long)]
    pub nick: Option<String>,

    /// Create a channel (optional custom code/name, or leave empty for random)
    #[arg(short, long, num_args(0..=1), default_missing_value = "")]
    pub create: Option<String>,

    /// Join an existing channel by code/name
    #[arg(short, long)]
    pub join: Option<String>,

    /// Save chat history locally to ~/.local/share/s-c-s/
    #[arg(long)]
    pub save_chat: bool,
}

pub fn run() -> Result<()> {
    let args = Cli::parse();
    run_with_args(args)
}

pub fn run_with_args(args: Cli) -> Result<()> {
    let addr = match &args.server {
        Some(s) => normalize_addr(s),
        None => {
            print_banner();
            prompt_server_addr()?
        }
    };

    let nickname = match &args.nick {
        Some(n) => validate_nickname(n).map_err(|e| anyhow::anyhow!(e))?,
        None => {
            if args.server.is_some() {
                print_banner();
            }
            prompt_nickname()?
        }
    };

    let mut stream = TcpStream::connect(&addr)
        .with_context(|| format!("could not connect to {addr} — is chat-server running?"))?;
    stream.set_nodelay(true)?;

    send(&mut stream, ClientMessage::Register { name: nickname.clone() })?;

    let (incoming_tx, incoming_rx) = unbounded::<ServerMessage>();
    let (outgoing_tx, outgoing_rx) = unbounded::<ClientMessage>();

    let reader_stream = stream.try_clone().context("failed to clone stream")?;
    let writer_stream = stream;

    thread::spawn(move || read_loop(reader_stream, incoming_tx));
    thread::spawn(move || write_loop(writer_stream, outgoing_rx));

    wait_for_registered(&incoming_rx)?;

    let mut initial_action = if let Some(code_arg) = args.create {
        let code = if code_arg.trim().is_empty() {
            None
        } else {
            Some(code_arg.trim().to_uppercase())
        };
        outgoing_tx.send(ClientMessage::CreateChannel {
            save_chat: args.save_chat,
            code,
        })?;
        Some(wait_for_channel_entry(&incoming_rx, &nickname)?)
    } else if let Some(code) = args.join {
        outgoing_tx.send(ClientMessage::JoinChannel {
            code: code.trim().to_uppercase(),
        })?;
        Some(wait_for_channel_entry(&incoming_rx, &nickname)?)
    } else {
        None
    };

    loop {
        let channel = match initial_action.take() {
            Some(ch) => ch,
            None => match channel_menu(&incoming_rx, &outgoing_tx, &nickname)? {
                MenuChoice::Enter(ch) => ch,
                MenuChoice::Quit => break,
            },
        };

        match tui::run_channel_session(channel, &incoming_rx, &outgoing_tx)? {
            SessionEnd::Switch => continue,
            SessionEnd::Quit => break,
        }
    }

    println!("{}", "Goodbye.".bright_black());
    Ok(())
}

fn print_banner() {
    println!();
    println!(
        "  {} — simple channel chat",
        "s-c-s".cyan().bold()
    );
    println!("  {}\n", "text-only CLI".bright_black());
}

fn prompt_server_addr() -> Result<String> {
    let input = Text::new("Server IP")
        .with_default(DEFAULT_ADDR)
        .with_help_message("127.0.0.1 for local, or LAN / Tailscale IP")
        .prompt()?;
    Ok(normalize_addr(&input))
}

fn prompt_nickname() -> Result<String> {
    loop {
        let name = Text::new("Nickname")
            .with_help_message("No spaces — use letters, numbers, _ or - (e.g. farhaan_2)")
            .prompt()?;
        match validate_nickname(&name) {
            Ok(name) => return Ok(name),
            Err(msg) => println!("{}", paint_error(&msg)),
        }
    }
}

fn wait_for_registered(incoming_rx: &Receiver<ServerMessage>) -> Result<()> {
    match incoming_rx.recv().context("server disconnected")? {
        ServerMessage::Registered { name } => {
            println!("Connected as {}.\n", paint_member(&name));
            Ok(())
        }
        ServerMessage::Error { message } => anyhow::bail!(message),
        other => anyhow::bail!("unexpected server message: {other:?}"),
    }
}

fn channel_menu(
    incoming_rx: &Receiver<ServerMessage>,
    outgoing_tx: &Sender<ClientMessage>,
    my_name: &str,
) -> Result<MenuChoice> {
    loop {
        let choice = Select::new(
            "What would you like to do?",
            vec!["Create a channel", "Join a channel", "Quit"],
        )
        .prompt();

        match choice {
            Ok("Create a channel") => {
                let custom_code = Text::new("Channel name / code (leave blank for random)")
                    .with_help_message("e.g. dev-team, rust-room, or press Enter for a random 6-letter code")
                    .prompt()?;
                let code = if custom_code.trim().is_empty() {
                    None
                } else {
                    Some(custom_code.trim().to_uppercase())
                };
                let save_chat = Confirm::new("Save chat on this device?")
                    .with_help_message("When on, messages are stored locally in ~/.local/share/s-c-s")
                    .with_default(false)
                    .prompt()?;
                outgoing_tx.send(ClientMessage::CreateChannel { save_chat, code })?;
                return Ok(MenuChoice::Enter(wait_for_channel_entry(
                    incoming_rx, my_name,
                )?));
            }
            Ok("Join a channel") => {
                let code = Text::new("Channel code")
                    .with_help_message("6-character code from whoever created the channel")
                    .prompt()?;
                let code = code.trim().to_uppercase();
                if code.is_empty() {
                    println!("{}", paint_error("Code cannot be empty."));
                    continue;
                }
                outgoing_tx.send(ClientMessage::JoinChannel { code })?;
                return Ok(MenuChoice::Enter(wait_for_channel_entry(
                    incoming_rx, my_name,
                )?));
            }
            Ok("Quit") | Err(_) => return Ok(MenuChoice::Quit),
            _ => {}
        }
    }
}

enum MenuChoice {
    Enter(ChannelState),
    Quit,
}

fn wait_for_channel_entry(
    incoming_rx: &Receiver<ServerMessage>,
    my_name: &str,
) -> Result<ChannelState> {
    loop {
        match incoming_rx.recv().context("server disconnected")? {
            ServerMessage::ChannelCreated { info } => {
                println!();
                println!("{}", paint_success("Channel created!"));
                println!("Share this code: {}", paint_channel_code(&info.code));
                if info.save_chat {
                    println!("{}", "Save chat: on (this device)".bright_black());
                }
                println!();
                return Ok(ChannelState::from_info(info, my_name));
            }
            ServerMessage::ChannelJoined { info } => {
                println!();
                println!("Joined channel {}.", paint_channel_code(&info.code));
                if info.save_chat {
                    println!("{}", "Save chat: on (this device)".bright_black());
                }
                return Ok(ChannelState::from_info(info, my_name));
            }
            ServerMessage::Error { message } => anyhow::bail!(message),
            other => eprintln!("(ignored while joining: {other:?})"),
        }
    }
}

fn send(stream: &mut TcpStream, msg: ClientMessage) -> Result<()> {
    let line = encode_client(&msg)?;
    writeln!(stream, "{line}")?;
    stream.flush()?;
    Ok(())
}

fn read_loop(mut stream: TcpStream, incoming_tx: Sender<ServerMessage>) {
    let reader = io::BufReader::new(&mut stream);
    for line in reader.lines() {
        match line {
            Ok(line) if !line.trim().is_empty() => match decode_server(&line) {
                Ok(msg) => {
                    if incoming_tx.send(msg).is_err() {
                        break;
                    }
                }
                Err(err) => eprintln!("invalid server message: {err}"),
            },
            Ok(_) => {}
            Err(_) => break,
        }
    }
}

fn write_loop(mut stream: TcpStream, outgoing_rx: Receiver<ClientMessage>) {
    for msg in outgoing_rx {
        if send(&mut stream, msg).is_err() {
            break;
        }
    }
}
