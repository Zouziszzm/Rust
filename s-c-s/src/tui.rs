use std::io::stdout;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
    MouseEvent, MouseEventKind,
};
use crossterm::execute;
use crossbeam_channel::Receiver;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

use crate::history;
use crate::protocol::{ChannelInfo, ClientMessage, ServerMessage};
use crate::session::{
    dm_candidates, member_style, ChatLine, ChannelState, InputAction, SessionEnd, parse_input,
};

const CHANNEL_ACTIONS: &[&str] = &["Create a channel", "Join a channel", "Back to menu"];
const SAVE_CHAT_OPTIONS: &[&str] = &["Save chat: On", "Save chat: Off"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerKind {
    DmRecipient,
    ChannelAction,
    SaveChatOnCreate,
    SaveChatToggle,
}

#[derive(Debug, Clone)]
pub struct Picker {
    pub kind: PickerKind,
    pub title: String,
    pub options: Vec<String>,
    pub filter: String,
    pub selected: usize,
}

impl Picker {
    pub fn new(kind: PickerKind, title: String, options: Vec<String>) -> Self {
        Self {
            kind,
            title,
            options,
            filter: String::new(),
            selected: 0,
        }
    }

    pub fn filtered_options(&self) -> Vec<&String> {
        if self.filter.is_empty() {
            self.options.iter().collect()
        } else {
            let q = self.filter.to_lowercase();
            self.options
                .iter()
                .filter(|opt| opt.to_lowercase().contains(&q))
                .collect()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    JoinCode,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Conversation {
    Channel,
    Dm(String),
}

pub struct ChannelApp {
    pub state: ChannelState,
    pub in_channel: bool,
    pub messages: Vec<ChatLine>,
    pub active_conv: Conversation,
    pub open_dms: Vec<String>,
    pub unread_dms: std::collections::HashMap<String, usize>,
    pub conv_scroll: std::collections::HashMap<Conversation, (usize, bool)>,
    pub input: String,
    pub cursor: usize,
    pub input_mode: InputMode,
    pub dm_autocomplete_idx: usize,
    pub scroll_offset: usize,
    pub auto_scroll: bool,
    pub unread_below: usize,
    pub show_help: bool,
    pub picker: Option<Picker>,
    pub status: String,
    pub done: Option<SessionEnd>,
    pub pending_switch: bool,
}

impl ChannelApp {
    pub fn new(state: ChannelState) -> Self {
        let code = state.code.clone();
        let mut app = Self {
            state,
            in_channel: true,
            messages: Vec::new(),
            active_conv: Conversation::Channel,
            open_dms: Vec::new(),
            unread_dms: std::collections::HashMap::new(),
            conv_scroll: std::collections::HashMap::new(),
            input: String::new(),
            cursor: 0,
            input_mode: InputMode::Normal,
            dm_autocomplete_idx: 0,
            scroll_offset: 0,
            auto_scroll: true,
            unread_below: 0,
            show_help: false,
            picker: None,
            status: "Type a message or /help".into(),
            done: None,
            pending_switch: false,
        };
        app.load_local_history();
        app.messages.push(ChatLine::System(format!(
            "Joined channel {code} — share the code so others can join"
        )));
        if app.state.save_chat {
            if let Ok(dir) = history::history_dir_display(&app.state.code) {
                app.messages.push(ChatLine::System(format!(
                    "Save chat on — stored at {dir}"
                )));
            }
        }
        app.scroll_to_bottom();
        app
    }

    fn load_local_history(&mut self) {
        if !self.state.save_chat {
            return;
        }
        if let Ok(mut past) = history::load_channel_history(&self.state.code) {
            if !past.is_empty() {
                past.push(ChatLine::System("─── saved history ───".into()));
                past.append(&mut self.messages);
                self.messages = past;
            }
        }
    }

    fn apply_info(&mut self, info: ChannelInfo) {
        let my_name = self.state.my_name.clone();
        self.state = ChannelState::from_info(info, &my_name);
    }

    fn maybe_save(&self, line: &ChatLine) {
        if !self.state.save_chat {
            return;
        }
        match line {
            ChatLine::Channel { .. } | ChatLine::DmReceived { .. } | ChatLine::DmSent { .. } => {
                let _ = history::append_line(&self.state.code, line);
            }
            _ => {}
        }
    }

    fn push_message(&mut self, line: ChatLine) {
        self.maybe_save(&line);
        self.messages.push(line);
        if self.auto_scroll {
            self.scroll_offset = 0;
            self.unread_below = 0;
        } else {
            self.unread_below += 1;
        }
    }

    fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
        self.auto_scroll = true;
        self.unread_below = 0;
    }

    fn switch_conversation(&mut self, target: Conversation) {
        if self.active_conv == target {
            return;
        }
        self.conv_scroll.insert(
            self.active_conv.clone(),
            (self.scroll_offset, self.auto_scroll),
        );

        if let Conversation::Dm(name) = &target {
            self.unread_dms.remove(name);
        }

        let (saved_offset, saved_auto) = self
            .conv_scroll
            .get(&target)
            .copied()
            .unwrap_or((0, true));
        self.scroll_offset = saved_offset;
        self.auto_scroll = saved_auto;
        self.unread_below = 0;

        self.active_conv = target;
        self.status = match &self.active_conv {
            Conversation::Channel => format!("Channel #{}", self.state.code),
            Conversation::Dm(name) => {
                format!("Chatting with @{name} — type message & press Enter")
            }
        };
    }

    fn all_conversations(&self) -> Vec<Conversation> {
        let mut convs = vec![Conversation::Channel];
        for dm in &self.open_dms {
            convs.push(Conversation::Dm(dm.clone()));
        }
        convs
    }

    fn next_conversation(&mut self) {
        let all = self.all_conversations();
        if all.len() <= 1 {
            self.status = "No other chat tabs open (use /dm to message someone)".into();
            return;
        }
        let pos = all.iter().position(|c| c == &self.active_conv).unwrap_or(0);
        let next = (pos + 1) % all.len();
        self.switch_conversation(all[next].clone());
    }

    fn prev_conversation(&mut self) {
        let all = self.all_conversations();
        if all.len() <= 1 {
            return;
        }
        let pos = all.iter().position(|c| c == &self.active_conv).unwrap_or(0);
        let prev = if pos == 0 { all.len() - 1 } else { pos - 1 };
        self.switch_conversation(all[prev].clone());
    }

    fn open_dm_conversation(&mut self, partner: &str) {
        if !self.open_dms.iter().any(|d| d.eq_ignore_ascii_case(partner)) {
            self.open_dms.push(partner.to_string());
        }
        self.switch_conversation(Conversation::Dm(partner.to_string()));
    }

    fn close_current_conversation(&mut self) {
        if let Conversation::Dm(name) = &self.active_conv {
            let name = name.clone();
            self.open_dms.retain(|d| !d.eq_ignore_ascii_case(&name));
            self.unread_dms.remove(&name);
            self.switch_conversation(Conversation::Channel);
            self.status = format!("Closed chat with @{name}");
        } else {
            self.status = "Main channel cannot be closed".into();
        }
    }

    fn dm_autocomplete_candidates(&self) -> Vec<String> {
        if !self.input.starts_with("/dm ") && self.input != "/dm" {
            return Vec::new();
        }
        let query = if self.input == "/dm" {
            ""
        } else {
            let rest = &self.input["/dm ".len()..];
            if rest.contains(char::is_whitespace) {
                return Vec::new();
            }
            rest.trim()
        };
        let q = query.to_lowercase();
        self.state
            .members
            .iter()
            .map(|m| m.name.clone())
            .filter(|n| {
                !n.eq_ignore_ascii_case(&self.state.my_name)
                    && (q.is_empty() || n.to_lowercase().contains(&q))
            })
            .collect()
    }

    fn open_dm_picker(&mut self) {
        let options = dm_candidates(&self.state);
        if options.is_empty() {
            self.status = "No other members to DM".into();
            return;
        }
        self.picker = Some(Picker::new(
            PickerKind::DmRecipient,
            "Direct message — Search or Tab/Enter to select".into(),
            options,
        ));
        self.show_help = false;
    }

    fn open_channel_picker(&mut self) {
        self.picker = Some(Picker::new(
            PickerKind::ChannelAction,
            "Change channel — Tab to cycle, Enter to select".into(),
            CHANNEL_ACTIONS.iter().map(|s| s.to_string()).collect(),
        ));
        self.in_channel = false;
        self.show_help = false;
        self.status = "Pick an action".into();
    }

    fn picker_next(&mut self) {
        if let Some(picker) = &mut self.picker {
            let count = picker.filtered_options().len();
            if count > 0 {
                picker.selected = (picker.selected + 1) % count;
            }
        }
    }

    fn picker_prev(&mut self) {
        if let Some(picker) = &mut self.picker {
            let count = picker.filtered_options().len();
            if count > 0 {
                picker.selected = if picker.selected == 0 {
                    count - 1
                } else {
                    picker.selected - 1
                };
            }
        }
    }

    fn cancel_overlay(&mut self) {
        self.picker = None;
        self.input_mode = InputMode::Normal;
        self.input.clear();
        self.cursor = 0;
        if self.in_channel {
            self.status = "Cancelled".into();
        }
    }

    fn confirm_picker(&mut self, outgoing: &crossbeam_channel::Sender<ClientMessage>) {
        let Some(picker) = self.picker.take() else {
            return;
        };
        let filtered = picker.filtered_options();
        let Some(&choice) = filtered.get(picker.selected.min(filtered.len().saturating_sub(1))) else {
            return;
        };
        let choice = choice.clone();

        match picker.kind {
            PickerKind::DmRecipient => {
                self.open_dm_conversation(&choice);
            }
            PickerKind::ChannelAction => match choice.as_str() {
                "Create a channel" => {
                    self.picker = Some(Picker::new(
                        PickerKind::SaveChatOnCreate,
                        "Save chat on this device? Tab to cycle".into(),
                        SAVE_CHAT_OPTIONS.iter().map(|s| s.to_string()).collect(),
                    ));
                }
                "Join a channel" => {
                    self.input_mode = InputMode::JoinCode;
                    self.input.clear();
                    self.cursor = 0;
                    self.status = "Enter channel code and press Enter".into();
                }
                _ => {
                    self.done = Some(SessionEnd::Switch);
                }
            },
            PickerKind::SaveChatOnCreate => {
                let save_chat = picker.selected == 0;
                let _ = outgoing.send(ClientMessage::CreateChannel {
                    save_chat,
                    code: None,
                });
                self.status = "Creating channel…".into();
            }
            PickerKind::SaveChatToggle => {
                if !self.state.is_creator() {
                    self.status = "Only the channel creator can change save chat".into();
                    return;
                }
                let enabled = picker.selected == 0;
                let _ = outgoing.send(ClientMessage::SetSaveChat { enabled });
                self.status = if enabled {
                    "Save chat turned on".into()
                } else {
                    "Save chat turned off".into()
                };
            }
        }
    }

    fn open_save_chat_picker(&mut self) {
        if !self.state.is_creator() {
            self.status = "Only the channel creator can change save chat".into();
            return;
        }
        self.picker = Some(Picker {
            kind: PickerKind::SaveChatToggle,
            title: "Save chat on all devices — Tab to cycle".into(),
            options: SAVE_CHAT_OPTIONS.iter().map(|s| s.to_string()).collect(),
            filter: String::new(),
            selected: if self.state.save_chat { 0 } else { 1 },
        });
        self.show_help = false;
    }

    fn handle_server(&mut self, msg: ServerMessage) {
        match msg {
            ServerMessage::ChannelMessage { from, text } => {
                self.push_message(ChatLine::Channel { from, text });
            }
            ServerMessage::DirectMessage { from, text } => {
                // Bell audio cue on DM
                print!("\x07");
                use std::io::Write;
                let _ = std::io::stdout().flush();

                if !self.open_dms.iter().any(|d| d.eq_ignore_ascii_case(&from)) {
                    self.open_dms.push(from.clone());
                }

                if self.active_conv != Conversation::Dm(from.clone()) {
                    *self.unread_dms.entry(from.clone()).or_insert(0) += 1;
                    self.status = format!("✉ DM from @{from}: \"{text}\" (press Tab to view)");
                }

                self.push_message(ChatLine::DmReceived { from, text });
            }
            ServerMessage::MemberUpdate { info } => {
                let old_names: std::collections::HashSet<String> =
                    self.state.members.iter().map(|m| m.name.clone()).collect();
                let new_names: std::collections::HashSet<String> =
                    info.members.iter().map(|m| m.name.clone()).collect();

                let mut diff = 0;
                for joined in new_names.difference(&old_names) {
                    if !joined.eq_ignore_ascii_case(&self.state.my_name) {
                        self.push_message(ChatLine::System(format!("→ {joined} joined")));
                        diff += 1;
                    }
                }
                for left in old_names.difference(&new_names) {
                    if !left.eq_ignore_ascii_case(&self.state.my_name) {
                        self.push_message(ChatLine::System(format!("← {left} left")));
                        diff += 1;
                    }
                }

                let count = info.members.len();
                self.apply_info(info);
                self.in_channel = true;
                if diff == 0 {
                    self.push_message(ChatLine::System(format!("{count} member(s) in channel")));
                }
            }
            ServerMessage::ChannelCreated { info } => {
                let code = info.code.clone();
                self.apply_info(info);
                self.in_channel = true;
                self.input_mode = InputMode::Normal;
                self.messages.clear();
                self.load_local_history();
                self.messages
                    .push(ChatLine::System(format!("Channel created — code: {code}")));
                if self.state.save_chat {
                    self.messages.push(ChatLine::System(
                        "Save chat on — new messages saved on each device".into(),
                    ));
                }
                self.scroll_to_bottom();
                self.status = format!("Share code: {code}");
            }
            ServerMessage::ChannelJoined { info } => {
                let code = info.code.clone();
                self.apply_info(info);
                self.in_channel = true;
                self.input_mode = InputMode::Normal;
                self.messages.clear();
                self.load_local_history();
                self.messages
                    .push(ChatLine::System(format!("Joined channel {code}")));
                self.scroll_to_bottom();
                self.status = "Joined channel".into();
            }
            ServerMessage::SaveChatChanged { info } => {
                let on = info.save_chat;
                self.apply_info(info);
                self.messages.push(ChatLine::System(format!(
                    "Save chat {} by {}",
                    if on { "enabled" } else { "disabled" },
                    self.state.creator
                )));
                self.scroll_to_bottom();
                self.status = if on {
                    "Save chat is on".into()
                } else {
                    "Save chat is off".into()
                };
            }
            ServerMessage::Error { message } => {
                self.status = message;
            }
            ServerMessage::ChannelLeft => {
                if self.pending_switch {
                    self.pending_switch = false;
                    self.open_channel_picker();
                }
            }
            ServerMessage::Registered { .. } => {}
        }
    }

    fn submit(&mut self, outgoing: &crossbeam_channel::Sender<ClientMessage>) {
        if self.picker.is_some() {
            self.confirm_picker(outgoing);
            return;
        }

        match &self.input_mode {
            InputMode::JoinCode => {
                let code = self.input.trim().to_uppercase();
                if code.is_empty() {
                    self.status = "Enter a channel code".into();
                    return;
                }
                let _ = outgoing.send(ClientMessage::JoinChannel { code });
                self.input.clear();
                self.cursor = 0;
                self.status = "Joining channel…".into();
                return;
            }
            InputMode::Normal => {}
        }

        let line = std::mem::take(&mut self.input);
        self.cursor = 0;
        if line.trim().is_empty() {
            return;
        }

        if !self.in_channel {
            self.status = "Join or create a channel first".into();
            return;
        }

        match parse_input(&line, &self.state) {
            None => {}
            Some(InputAction::ChannelMessage(text)) => {
                match &self.active_conv {
                    Conversation::Channel => {
                        let _ = outgoing.send(ClientMessage::ChannelMessage { text });
                        self.scroll_to_bottom();
                        self.status = "Message sent".into();
                    }
                    Conversation::Dm(partner) => {
                        let partner = partner.clone();
                        let line = ChatLine::DmSent {
                            to: partner.clone(),
                            text: text.clone(),
                        };
                        self.push_message(line);
                        let _ = outgoing.send(ClientMessage::DirectMessage {
                            to: partner,
                            text,
                        });
                        self.scroll_to_bottom();
                        self.status = "DM sent".into();
                    }
                }
            }
            Some(InputAction::DirectMessage { to, text }) => {
                self.open_dm_conversation(&to);
                if !text.is_empty() {
                    let line = ChatLine::DmSent {
                        to: to.clone(),
                        text: text.clone(),
                    };
                    self.push_message(line);
                    let _ = outgoing.send(ClientMessage::DirectMessage { to, text });
                    self.scroll_to_bottom();
                    self.status = "DM sent".into();
                } else {
                    self.status = format!("Switched to DM with @{to}");
                }
            }
            Some(InputAction::CloseConversation) => {
                self.close_current_conversation();
            }
            Some(InputAction::ToggleDmFilter) => {
                self.next_conversation();
            }
            Some(InputAction::ShowAllMessages) => {
                self.switch_conversation(Conversation::Channel);
            }
            Some(InputAction::OpenDmPicker) => self.open_dm_picker(),
            Some(InputAction::OpenSaveChatPicker) => self.open_save_chat_picker(),
            Some(InputAction::ShowMembers) => {
                self.show_help = false;
                self.status = format!("{} member(s) — see panel →", self.state.members.len());
            }
            Some(InputAction::Help) => {
                self.show_help = !self.show_help;
                self.status = if self.show_help {
                    "Help open — /help to close".into()
                } else {
                    "Help closed".into()
                };
            }
            Some(InputAction::Switch) => {
                self.pending_switch = true;
                let _ = outgoing.send(ClientMessage::LeaveChannel);
                self.status = "Leaving channel…".into();
            }
            Some(InputAction::Quit) => {
                if self.in_channel {
                    let _ = outgoing.send(ClientMessage::LeaveChannel);
                }
                self.done = Some(SessionEnd::Quit);
            }
            Some(InputAction::Error(msg)) => self.status = msg,
        }
    }

    fn handle_key(
        &mut self,
        key: crossterm::event::KeyEvent,
        outgoing: &crossbeam_channel::Sender<ClientMessage>,
    ) -> Option<SessionEnd> {
        if key.kind != KeyEventKind::Press {
            return None;
        }

        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            if self.in_channel {
                let _ = outgoing.send(ClientMessage::LeaveChannel);
            }
            return Some(SessionEnd::Quit);
        }

        if let Some(picker) = &mut self.picker {
            if picker.kind == PickerKind::DmRecipient {
                match key.code {
                    KeyCode::Tab | KeyCode::Down => {
                        self.picker_next();
                        return None;
                    }
                    KeyCode::BackTab | KeyCode::Up => {
                        self.picker_prev();
                        return None;
                    }
                    KeyCode::Enter => {
                        self.confirm_picker(outgoing);
                        return None;
                    }
                    KeyCode::Esc => {
                        self.cancel_overlay();
                        return None;
                    }
                    KeyCode::Backspace => {
                        if let Some(p) = &mut self.picker {
                            p.filter.pop();
                            p.selected = 0;
                        }
                        return None;
                    }
                    KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                        if let Some(p) = &mut self.picker {
                            p.filter.push(c);
                            p.selected = 0;
                        }
                        return None;
                    }
                    _ => return None,
                }
            } else {
                match key.code {
                    KeyCode::Tab | KeyCode::Down => self.picker_next(),
                    KeyCode::BackTab | KeyCode::Up => self.picker_prev(),
                    KeyCode::Enter => self.confirm_picker(outgoing),
                    KeyCode::Esc => self.cancel_overlay(),
                    _ => {}
                }
                return None;
            }
        }

        let auto_candidates = self.dm_autocomplete_candidates();
        if !auto_candidates.is_empty() {
            match key.code {
                KeyCode::Down => {
                    self.dm_autocomplete_idx =
                        (self.dm_autocomplete_idx + 1) % auto_candidates.len();
                    return None;
                }
                KeyCode::Up => {
                    self.dm_autocomplete_idx = if self.dm_autocomplete_idx == 0 {
                        auto_candidates.len().saturating_sub(1)
                    } else {
                        self.dm_autocomplete_idx - 1
                    };
                    return None;
                }
                KeyCode::Tab => {
                    let sel = self.dm_autocomplete_idx.min(auto_candidates.len().saturating_sub(1));
                    let name = &auto_candidates[sel];
                    self.input = format!("/dm {name} ");
                    self.cursor = self.input.len();
                    self.dm_autocomplete_idx = 0;
                    return None;
                }
                KeyCode::Enter => {
                    let sel = self.dm_autocomplete_idx.min(auto_candidates.len().saturating_sub(1));
                    let target_name = auto_candidates[sel].clone();
                    self.input.clear();
                    self.cursor = 0;
                    self.dm_autocomplete_idx = 0;
                    self.open_dm_conversation(&target_name);
                    return None;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Tab => {
                self.next_conversation();
            }
            KeyCode::BackTab => {
                self.prev_conversation();
            }
            KeyCode::F(2) => {
                self.next_conversation();
            }
            KeyCode::Esc => {
                if self.input_mode != InputMode::Normal {
                    self.input_mode = InputMode::Normal;
                    self.input.clear();
                    self.cursor = 0;
                    self.status = "Cancelled".into();
                } else if !self.input.is_empty() {
                    self.input.clear();
                    self.cursor = 0;
                } else if self.active_conv != Conversation::Channel {
                    self.switch_conversation(Conversation::Channel);
                } else {
                    self.show_help = false;
                }
            }
            KeyCode::Enter => self.submit(outgoing),
            KeyCode::Backspace => {
                if self.cursor > 0 && self.cursor <= self.input.len() {
                    self.cursor -= 1;
                    self.input.remove(self.cursor);
                }
            }
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
            }
            KeyCode::Right => {
                if self.cursor < self.input.len() {
                    self.cursor += 1;
                }
            }
            KeyCode::Home => {
                self.cursor = 0;
            }
            KeyCode::End => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.scroll_to_bottom();
                } else {
                    self.cursor = self.input.len();
                }
            }
            KeyCode::Char('w') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if self.cursor > 0 {
                    let before = &self.input[..self.cursor];
                    let trimmed = before.trim_end();
                    let new_pos = trimmed.rfind(char::is_whitespace).map(|i| i + 1).unwrap_or(0);
                    self.input.drain(new_pos..self.cursor);
                    self.cursor = new_pos;
                }
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.input.drain(..self.cursor);
                self.cursor = 0;
            }
            KeyCode::Char(c) => {
                let to_insert = if self.input_mode == InputMode::JoinCode {
                    if c.is_ascii_alphanumeric() {
                        Some(c.to_ascii_uppercase())
                    } else {
                        None
                    }
                } else {
                    Some(c)
                };

                if let Some(c) = to_insert {
                    if self.cursor <= self.input.len() {
                        self.input.insert(self.cursor, c);
                        self.cursor += 1;
                    } else {
                        self.input.push(c);
                        self.cursor = self.input.len();
                    }
                }
                self.show_help = false;
            }
            KeyCode::PageUp => {
                self.auto_scroll = false;
                self.scroll_offset = self.scroll_offset.saturating_add(8);
            }
            KeyCode::PageDown => {
                self.scroll_offset = self.scroll_offset.saturating_sub(8);
                if self.scroll_offset == 0 {
                    self.auto_scroll = true;
                    self.unread_below = 0;
                }
            }
            _ => {}
        }

        None
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) {
        if self.picker.is_some() {
            match mouse.kind {
                MouseEventKind::ScrollUp => self.picker_prev(),
                MouseEventKind::ScrollDown => self.picker_next(),
                _ => {}
            }
            return;
        }

        match mouse.kind {
            MouseEventKind::ScrollUp => {
                self.auto_scroll = false;
                self.scroll_offset = self.scroll_offset.saturating_add(3);
            }
            MouseEventKind::ScrollDown => {
                self.scroll_offset = self.scroll_offset.saturating_sub(3);
                if self.scroll_offset == 0 {
                    self.auto_scroll = true;
                    self.unread_below = 0;
                }
            }
            _ => {}
        }
    }
}

pub fn run_channel_session(
    state: ChannelState,
    incoming_rx: &Receiver<ServerMessage>,
    outgoing_tx: &crossbeam_channel::Sender<ClientMessage>,
) -> Result<SessionEnd> {
    let mut terminal = ratatui::init();
    let _ = execute!(stdout(), EnableMouseCapture);
    let result = run_loop(&mut terminal, state, incoming_rx, outgoing_tx);
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut ratatui::DefaultTerminal,
    state: ChannelState,
    incoming_rx: &Receiver<ServerMessage>,
    outgoing_tx: &crossbeam_channel::Sender<ClientMessage>,
) -> Result<SessionEnd> {
    let mut app = ChannelApp::new(state);

    loop {
        while let Ok(msg) = incoming_rx.try_recv() {
            app.handle_server(msg);
        }

        if let Some(end) = app.done.take() {
            if app.in_channel {
                drain_channel_left(incoming_rx);
            }
            return Ok(end);
        }

        terminal.draw(|frame| draw(frame, &app))?;

        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) => {
                    if let Some(end) = app.handle_key(key, outgoing_tx) {
                        if app.in_channel {
                            drain_channel_left(incoming_rx);
                        }
                        return Ok(end);
                    }
                }
                Event::Mouse(mouse) => {
                    app.handle_mouse(mouse);
                }
                Event::Resize(..) => {}
                _ => {}
            }
        }

        if incoming_rx.is_empty()
            && matches!(
                incoming_rx.try_recv(),
                Err(crossbeam_channel::TryRecvError::Disconnected)
            )
        {
            return Ok(SessionEnd::Quit);
        }
    }
}

fn drain_channel_left(incoming_rx: &Receiver<ServerMessage>) {
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        if let Ok(ServerMessage::ChannelLeft) = incoming_rx.recv_timeout(Duration::from_millis(200))
        {
            return;
        }
    }
}

pub fn draw(frame: &mut Frame, app: &ChannelApp) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(area);

    let total_unread_dms: usize = app.unread_dms.values().sum();

    let header_text = if app.in_channel {
        let save = if app.state.save_chat {
            Span::styled("  |  save: on", Style::new().fg(Color::Green))
        } else {
            Span::styled("  |  save: off", Style::new().fg(Color::DarkGray))
        };
        let dm_span = if total_unread_dms > 0 {
            Span::styled(
                format!("  |  ✉ {total_unread_dms} unread DM(s) [Tab]"),
                Style::new().fg(Color::Magenta).bold(),
            )
        } else if !app.open_dms.is_empty() {
            Span::styled(
                format!("  |  ✉ {} active DM(s) [Tab]", app.open_dms.len()),
                Style::new().fg(Color::LightMagenta),
            )
        } else {
            Span::raw("")
        };

        Line::from(vec![
            Span::styled("Channel ", Style::new().fg(Color::Cyan).bold()),
            Span::styled(
                app.state.code.clone(),
                Style::new().fg(Color::Yellow).bold(),
            ),
            Span::raw("  |  "),
            Span::styled(
                format!("{} member(s)", app.state.members.len()),
                Style::new().fg(Color::LightCyan),
            ),
            dm_span,
            save,
            Span::raw("  |  "),
            Span::styled(
                format!("you: {}", app.state.my_name),
                member_style(&app.state.my_name),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled("No channel", Style::new().fg(Color::Yellow).bold()),
            Span::raw("  |  "),
            Span::styled(
                format!("you: {}", app.state.my_name),
                member_style(&app.state.my_name),
            ),
        ])
    };

    frame.render_widget(
        Paragraph::new(header_text).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" s-c-s ")
                .border_style(Style::new().fg(Color::Cyan)),
        ),
        chunks[0],
    );

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(72), Constraint::Percentage(28)])
        .split(chunks[1]);

    draw_messages(frame, body[0], app);
    draw_members(frame, body[1], app);

    let input_title = match &app.input_mode {
        InputMode::Normal => match &app.active_conv {
            Conversation::Channel => format!(" Message (#{}) ", app.state.code),
            Conversation::Dm(partner) => format!(" Direct message to @{partner} "),
        },
        InputMode::JoinCode => " Channel code ".to_string(),
    };

    frame.render_widget(
        Paragraph::new(app.input.as_str())
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(input_title)
                    .border_style(match &app.active_conv {
                        Conversation::Channel => Style::new().fg(Color::DarkGray),
                        Conversation::Dm(_) => Style::new().fg(Color::Magenta),
                    }),
            )
            .style(Style::new().fg(Color::White)),
        chunks[2],
    );

    // Position cursor in input box
    let input_inner_x = chunks[2].x + 1;
    let input_inner_y = chunks[2].y + 1;
    let max_cursor_x = chunks[2].width.saturating_sub(2);
    let cursor_x = input_inner_x + (app.cursor as u16).min(max_cursor_x);
    frame.set_cursor_position((cursor_x, input_inner_y));

    let footer_hint = if app.picker.is_some() {
        "Type to search  Tab/Arrows navigate  Enter select  Esc cancel"
    } else if !app.dm_autocomplete_candidates().is_empty() {
        "Tab complete name  Enter chat  Up/Down select  Esc cancel"
    } else if app.active_conv != Conversation::Channel {
        "Enter send  Tab next chat  Esc return to channel  /close  /help"
    } else {
        "Enter send  Tab switch chat  PgUp/Dn scroll  /dm picker  /help"
    };

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(&app.status, Style::new().fg(Color::DarkGray)),
            Span::raw("  |  "),
            Span::styled(footer_hint, Style::new().fg(Color::DarkGray)),
        ])),
        chunks[3],
    );

    if app.show_help {
        draw_help_popup(frame, area);
    }
    if let Some(picker) = &app.picker {
        draw_picker_popup(frame, area, picker);
    } else {
        let auto_candidates = app.dm_autocomplete_candidates();
        if !auto_candidates.is_empty() {
            let candidate_count = auto_candidates.len().min(6);
            let popup_height = (candidate_count as u16) + 2;
            let popup_width = 38.min(chunks[2].width.saturating_sub(4));
            let popup_x = chunks[2].x + 2;
            let popup_y = chunks[2].y.saturating_sub(popup_height);

            let popup_area = Rect::new(popup_x, popup_y, popup_width, popup_height);
            frame.render_widget(Clear, popup_area);

            let items: Vec<ListItem> = auto_candidates
                .iter()
                .take(6)
                .enumerate()
                .map(|(i, name)| {
                    let is_sel =
                        i == app.dm_autocomplete_idx.min(auto_candidates.len().saturating_sub(1));
                    let prefix = if is_sel { "▸ @" } else { "  @" };
                    let style = if is_sel {
                        member_style(name).bold()
                    } else {
                        member_style(name).add_modifier(Modifier::DIM)
                    };
                    ListItem::new(Line::from(vec![
                        Span::styled(prefix, Style::new().fg(Color::Cyan)),
                        Span::styled(name.clone(), style),
                    ]))
                })
                .collect();

            let auto_block = Block::default()
                .borders(Borders::ALL)
                .title(Line::from(vec![
                    Span::styled(" Tab", Style::new().fg(Color::Yellow).bold()),
                    Span::styled(" complete • ", Style::new().fg(Color::DarkGray)),
                    Span::styled("Enter", Style::new().fg(Color::Green).bold()),
                    Span::styled(" chat ", Style::new().fg(Color::DarkGray)),
                ]))
                .border_style(Style::new().fg(Color::LightCyan));

            frame.render_widget(List::new(items).block(auto_block), popup_area);
        }
    }
}

fn draw_picker_popup(frame: &mut Frame, area: Rect, picker: &Picker) {
    let popup = centered_rect(52, 45, area);
    frame.render_widget(Clear, popup);

    let filtered = picker.filtered_options();

    if picker.kind == PickerKind::DmRecipient {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(4)])
            .split(popup);

        let search_block = Block::default()
            .borders(Borders::ALL)
            .title(" Search Member (type name) ")
            .border_style(Style::new().fg(Color::Cyan));

        let search_text = Line::from(vec![
            Span::styled(" 🔍 ", Style::new().fg(Color::Cyan)),
            Span::styled(
                if picker.filter.is_empty() {
                    "Type to search…".to_string()
                } else {
                    picker.filter.clone()
                },
                if picker.filter.is_empty() {
                    Style::new().fg(Color::DarkGray).italic()
                } else {
                    Style::new().fg(Color::White).bold()
                },
            ),
            Span::styled("▎", Style::new().fg(Color::Cyan)),
        ]);
        frame.render_widget(Paragraph::new(search_text).block(search_block), chunks[0]);

        let items: Vec<ListItem> = if filtered.is_empty() {
            vec![ListItem::new(Line::from(Span::styled(
                "  No members match search query",
                Style::new().fg(Color::DarkGray).italic(),
            )))]
        } else {
            filtered
                .iter()
                .enumerate()
                .map(|(i, &opt)| {
                    let prefix = if i == picker.selected { "▸ @" } else { "  @" };
                    let style = if i == picker.selected {
                        member_style(opt).bold()
                    } else {
                        member_style(opt).add_modifier(Modifier::DIM)
                    };
                    ListItem::new(Line::from(vec![
                        Span::styled(prefix, Style::new().fg(Color::Cyan)),
                        Span::styled(opt.clone(), style),
                    ]))
                })
                .collect()
        };

        let list_block = Block::default()
            .borders(Borders::ALL)
            .title(format!(
                " Direct Message ({}/{}) ",
                filtered.len(),
                picker.options.len()
            ))
            .title_bottom(Line::from(vec![
                Span::styled(
                    " ↑/↓ navigate • Enter open chat • Esc cancel ",
                    Style::new().fg(Color::DarkGray),
                ),
            ]))
            .border_style(Style::new().fg(Color::Magenta));

        frame.render_widget(List::new(items).block(list_block), chunks[1]);
    } else {
        let items: Vec<ListItem> = filtered
            .iter()
            .enumerate()
            .map(|(i, &opt)| {
                let prefix = if i == picker.selected { "▸ " } else { "  " };
                let style = if i == picker.selected {
                    Style::new().fg(Color::Yellow).bold()
                } else {
                    Style::new().fg(Color::Gray)
                };
                ListItem::new(Line::from(vec![
                    Span::styled(prefix, Style::new().fg(Color::Cyan)),
                    Span::styled(opt.clone(), style),
                ]))
            })
            .collect();

        let title = match picker.kind {
            PickerKind::DmRecipient => " Direct Message ",
            PickerKind::ChannelAction => " Change Channel ",
            PickerKind::SaveChatOnCreate | PickerKind::SaveChatToggle => " Save Chat ",
        };

        frame.render_widget(
            List::new(items).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(title)
                    .title_bottom(picker.title.as_str())
                    .border_style(Style::new().fg(Color::Magenta)),
            ),
            popup,
        );
    }
}

fn draw_messages(frame: &mut Frame, area: Rect, app: &ChannelApp) {
    let visible_messages: Vec<&ChatLine> = match &app.active_conv {
        Conversation::Channel => app
            .messages
            .iter()
            .filter(|m| {
                matches!(
                    m,
                    ChatLine::Channel { .. } | ChatLine::System(..) | ChatLine::Error(..)
                )
            })
            .collect(),
        Conversation::Dm(partner) => app
            .messages
            .iter()
            .filter(|m| match m {
                ChatLine::DmReceived { from, .. } => from.eq_ignore_ascii_case(partner),
                ChatLine::DmSent { to, .. } => to.eq_ignore_ascii_case(partner),
                _ => false,
            })
            .collect(),
    };

    let lines: Vec<Line> = if visible_messages.is_empty() {
        match &app.active_conv {
            Conversation::Channel => vec![Line::from(Span::styled(
                "No channel messages yet. Say hello!",
                Style::new().fg(Color::DarkGray).italic(),
            ))],
            Conversation::Dm(partner) => vec![Line::from(Span::styled(
                format!("No direct messages with @{partner} yet. Say hi!"),
                Style::new().fg(Color::DarkGray).italic(),
            ))],
        }
    } else {
        visible_messages
            .iter()
            .map(|line| message_line(line, &app.state.my_name))
            .collect()
    };

    let inner_height = area.height.saturating_sub(2) as usize;
    let total_lines = lines.len();

    let top_skip = if total_lines <= inner_height {
        0
    } else {
        let max_scroll = total_lines - inner_height;
        let scroll_up = app.scroll_offset.min(max_scroll);
        max_scroll - scroll_up
    };

    // Build tab bar for title
    let mut title_spans = Vec::new();
    title_spans.push(Span::raw(" "));

    let is_chan = app.active_conv == Conversation::Channel;
    let chan_style = if is_chan {
        Style::new().fg(Color::Yellow).bold()
    } else {
        Style::new().fg(Color::DarkGray)
    };
    title_spans.push(Span::styled(format!("[ #{}{} ]", app.state.code, if is_chan { "" } else { "" }), chan_style));

    for dm in &app.open_dms {
        title_spans.push(Span::raw(" "));
        let is_active = app.active_conv == Conversation::Dm(dm.clone());
        let unread = app.unread_dms.get(dm).copied().unwrap_or(0);

        let dm_style = if is_active {
            Style::new().fg(Color::Magenta).bold()
        } else if unread > 0 {
            Style::new().fg(Color::LightMagenta).bold()
        } else {
            Style::new().fg(Color::DarkGray)
        };

        let label = if unread > 0 {
            format!("[ @{} ({}) ]", dm, unread)
        } else {
            format!("[ @{} ]", dm)
        };
        title_spans.push(Span::styled(label, dm_style));
    }

    if app.unread_below > 0 {
        title_spans.push(Span::styled(
            format!(" (↓ {} new - PgDn)", app.unread_below),
            Style::new().fg(Color::Yellow),
        ));
    }
    title_spans.push(Span::raw(" "));

    let border_color = match &app.active_conv {
        Conversation::Channel => Color::DarkGray,
        Conversation::Dm(_) => Color::Magenta,
    };

    frame.render_widget(
        Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(Line::from(title_spans))
                    .border_style(Style::new().fg(border_color)),
            )
            .wrap(Wrap { trim: false })
            .scroll((top_skip as u16, 0)),
        area,
    );
}

fn message_line(line: &ChatLine, my_name: &str) -> Line<'static> {
    match line {
        ChatLine::Channel { from, text } => {
            if from.eq_ignore_ascii_case(my_name) {
                Line::from(vec![
                    Span::styled("[", Style::new().fg(Color::DarkGray)),
                    Span::styled(from.clone(), member_style(from)),
                    Span::styled(" (you)", Style::new().fg(Color::DarkGray)),
                    Span::styled("] ", Style::new().fg(Color::DarkGray)),
                    Span::styled(text.clone(), Style::new().fg(Color::White)),
                ])
            } else {
                Line::from(vec![
                    Span::styled("[", Style::new().fg(Color::DarkGray)),
                    Span::styled(from.clone(), member_style(from)),
                    Span::styled("] ", Style::new().fg(Color::DarkGray)),
                    Span::styled(text.clone(), Style::new().fg(Color::White)),
                ])
            }
        }
        ChatLine::DmReceived { from, text } => Line::from(vec![
            Span::styled("▎ ", Style::new().fg(Color::Magenta).bold()),
            Span::styled("from ", Style::new().fg(Color::Magenta)),
            Span::styled(from.clone(), member_style(from)),
            Span::styled(": ", Style::new().fg(Color::Magenta)),
            Span::styled(text.clone(), Style::new().fg(Color::White)),
        ]),
        ChatLine::DmSent { to, text } => Line::from(vec![
            Span::styled("▎ ", Style::new().fg(Color::LightMagenta)),
            Span::styled("to ", Style::new().fg(Color::LightMagenta)),
            Span::styled(to.clone(), member_style(to)),
            Span::styled(": ", Style::new().fg(Color::LightMagenta)),
            Span::styled(text.clone(), Style::new().fg(Color::White)),
        ]),
        ChatLine::System(text) => Line::from(vec![
            Span::styled("  • ", Style::new().fg(Color::Cyan)),
            Span::styled(text.clone(), Style::new().fg(Color::DarkGray).italic()),
        ]),
        ChatLine::Error(text) => Line::from(vec![
            Span::styled("  ⚠ ", Style::new().fg(Color::Red).bold()),
            Span::styled(text.clone(), Style::new().fg(Color::Red)),
        ]),
    }
}

fn draw_members(frame: &mut Frame, area: Rect, app: &ChannelApp) {
    let items: Vec<ListItem> = app
        .state
        .members
        .iter()
        .map(|m| {
            let is_you = m.name.eq_ignore_ascii_case(&app.state.my_name);
            let is_creator = m.name.eq_ignore_ascii_case(&app.state.creator);
            let unread = app.unread_dms.get(&m.name).copied().unwrap_or(0);
            let is_open = app.open_dms.iter().any(|d| d.eq_ignore_ascii_case(&m.name));

            let mut spans = vec![
                Span::styled(m.name.clone(), member_style(&m.name)),
            ];

            if is_creator {
                spans.push(Span::styled(" ★", Style::new().fg(Color::Yellow)));
            }
            if unread > 0 {
                spans.push(Span::styled(format!(" ✉{}", unread), Style::new().fg(Color::Magenta).bold()));
            } else if is_open && !is_you {
                spans.push(Span::styled(" ✉", Style::new().fg(Color::DarkGray)));
            }
            if is_you {
                spans.push(Span::styled(" (you)", Style::new().fg(Color::DarkGray)));
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    frame.render_widget(
        List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Members ({}) ", app.state.members.len()))
                .border_style(Style::new().fg(Color::DarkGray)),
        ),
        area,
    );
}

fn draw_help_popup(frame: &mut Frame, area: Rect) {
    let popup = centered_rect(65, 60, area);
    frame.render_widget(Clear, popup);

    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled("Chat Tabs & Navigation", Style::new().fg(Color::Cyan).bold())),
            Line::from("Tab                   switch between channel & private DM chats"),
            Line::from("Shift+Tab             switch to previous chat tab"),
            Line::from("Esc                   return to channel / clear input"),
            Line::from(""),
            Line::from(Span::styled("Commands", Style::new().fg(Color::Cyan).bold())),
            Line::from("<message>             send message to active chat tab"),
            Line::from("/dm                   pick a member to open private chat"),
            Line::from("/dm <user> <message>  open DM tab with user and send message"),
            Line::from("/close                close current DM tab"),
            Line::from("/savechat             toggle save chat (creator only)"),
            Line::from("/switch               change channel"),
            Line::from("/quit                 exit"),
            Line::from("/help                 toggle this panel"),
            Line::from(""),
            Line::from(Span::styled("Editing & Scrolling", Style::new().fg(Color::Yellow).bold())),
            Line::from("Mouse Wheel / PgUp/Dn scroll message history"),
            Line::from("Left / Right / Home   cursor movement"),
            Line::from("Ctrl+W / Ctrl+U       delete word / delete line"),
            Line::from(""),
            Line::from(Span::styled("Esc to close", Style::new().fg(Color::DarkGray))),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Help ")
                .border_style(Style::new().fg(Color::Yellow)),
        )
        .wrap(Wrap { trim: true }),
        popup,
    );
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
