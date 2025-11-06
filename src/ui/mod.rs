use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{
        Block, Borders, Cell, List, ListItem, Paragraph, Row, Table, Tabs, Sparkline, Gauge,
    },
    Frame, Terminal,
};
use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

use crate::aggregator::NetworkState;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Processes,
    Connections,
    Overview,
}

struct App {
    current_tab: Tab,
    selected_process: usize,
    selected_connection: usize,
    sort_by: SortBy,
}

#[derive(Clone, Copy)]
enum SortBy {
    Bandwidth,
    Name,
    Connections,
}

impl App {
    fn new() -> Self {
        Self {
            current_tab: Tab::Overview,
            selected_process: 0,
            selected_connection: 0,
            sort_by: SortBy::Bandwidth,
        }
    }

    fn next_tab(&mut self) {
        self.current_tab = match self.current_tab {
            Tab::Overview => Tab::Processes,
            Tab::Processes => Tab::Connections,
            Tab::Connections => Tab::Overview,
        };
    }

    fn previous_tab(&mut self) {
        self.current_tab = match self.current_tab {
            Tab::Overview => Tab::Connections,
            Tab::Processes => Tab::Overview,
            Tab::Connections => Tab::Processes,
        };
    }
}

pub async fn run_tui(state: Arc<RwLock<NetworkState>>, refresh_ms: u64) -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    // Main loop
    let result = run_app(&mut terminal, &mut app, state, refresh_ms).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

async fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    state: Arc<RwLock<NetworkState>>,
    refresh_ms: u64,
) -> Result<()> {
    loop {
        // Draw UI
        {
            let state_guard = state.read().await;
            terminal.draw(|f| ui(f, app, &state_guard))?;
        }

        // Handle input with timeout
        if event::poll(Duration::from_millis(refresh_ms))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Tab => app.next_tab(),
                    KeyCode::BackTab => app.previous_tab(),
                    KeyCode::Up => {
                        if app.current_tab == Tab::Processes && app.selected_process > 0 {
                            app.selected_process -= 1;
                        } else if app.current_tab == Tab::Connections && app.selected_connection > 0 {
                            app.selected_connection -= 1;
                        }
                    }
                    KeyCode::Down => {
                        if app.current_tab == Tab::Processes {
                            app.selected_process += 1;
                        } else if app.current_tab == Tab::Connections {
                            app.selected_connection += 1;
                        }
                    }
                    KeyCode::Char('b') => app.sort_by = SortBy::Bandwidth,
                    KeyCode::Char('n') => app.sort_by = SortBy::Name,
                    KeyCode::Char('c') => app.sort_by = SortBy::Connections,
                    _ => {}
                }
            }
        }
    }
}

fn ui(f: &mut Frame, app: &App, state: &NetworkState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.size());

    // Title
    let title = Paragraph::new("NetFlow - Real-time Network Traffic Analyzer")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Tabs
    let tabs = Tabs::new(vec!["Overview", "Processes", "Connections"])
        .select(match app.current_tab {
            Tab::Overview => 0,
            Tab::Processes => 1,
            Tab::Connections => 2,
        })
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(tabs, chunks[2]);

    // Content based on current tab
    match app.current_tab {
        Tab::Overview => render_overview(f, chunks[1], state),
        Tab::Processes => render_processes(f, chunks[1], state, app),
        Tab::Connections => render_connections(f, chunks[1], state, app),
    }
}

fn render_overview(f: &mut Frame, area: Rect, state: &NetworkState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    // Total bandwidth
    let (sent_bps, recv_bps) = state.get_total_bandwidth();
    let total_bandwidth = Paragraph::new(format!(
        "Total Bandwidth: ↑ {} ↓ {}",
        format_bytes(sent_bps),
        format_bytes(recv_bps)
    ))
    .style(Style::default().fg(Color::Green))
    .block(Block::default().borders(Borders::ALL).title("Bandwidth"));
    f.render_widget(total_bandwidth, chunks[0]);

    // Active connections
    let conn_count = state.get_connection_count();
    let connections = Paragraph::new(format!("Active Connections: {}", conn_count))
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL).title("Connections"));
    f.render_widget(connections, chunks[1]);

    // Packets
    let packets = Paragraph::new(format!("Total Packets: {}", state.get_total_packets()))
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL).title("Packets"));
    f.render_widget(packets, chunks[2]);

    // Uptime
    let uptime = state.get_uptime();
    let uptime_text = format!(
        "Uptime: {}h {}m {}s",
        uptime.as_secs() / 3600,
        (uptime.as_secs() % 3600) / 60,
        uptime.as_secs() % 60
    );
    let uptime_widget = Paragraph::new(uptime_text)
        .style(Style::default().fg(Color::Magenta))
        .block(Block::default().borders(Borders::ALL).title("System"));
    f.render_widget(uptime_widget, chunks[3]);
}

fn render_processes(f: &mut Frame, area: Rect, state: &NetworkState, app: &App) {
    let mut processes = state.get_processes();

    // Sort processes
    match app.sort_by {
        SortBy::Bandwidth => {
            processes.sort_by_key(|p| std::cmp::Reverse(p.total_bytes()));
        }
        SortBy::Name => {
            processes.sort_by(|a, b| a.process.name.cmp(&b.process.name));
        }
        SortBy::Connections => {
            processes.sort_by_key(|p| std::cmp::Reverse(p.connections.len()));
        }
    }

    let rows: Vec<Row> = processes
        .iter()
        .map(|proc| {
            let (sent_bps, recv_bps) = proc.current_bandwidth();
            Row::new(vec![
                Cell::from(proc.process.pid.to_string()),
                Cell::from(proc.process.display_name()),
                Cell::from(format_bytes(sent_bps)),
                Cell::from(format_bytes(recv_bps)),
                Cell::from(proc.connections.len().to_string()),
                Cell::from(format_bytes(proc.total_bytes())),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        &[
            Constraint::Length(8),
            Constraint::Length(25),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Length(15),
        ],
    )
    .header(
        Row::new(vec!["PID", "Process", "Upload", "Download", "Conns", "Total"])
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .bottom_margin(1),
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Processes (Press 'b' for bandwidth, 'n' for name, 'c' for connections)"),
    )
    .style(Style::default().fg(Color::White));

    f.render_widget(table, area);
}

fn render_connections(f: &mut Frame, area: Rect, state: &NetworkState, app: &App) {
    let connections = state.get_connections();

    let rows: Vec<Row> = connections
        .iter()
        .map(|conn| {
            let process_name = conn
                .process
                .as_ref()
                .map(|p| p.display_name())
                .unwrap_or_else(|| "Unknown".to_string());

            Row::new(vec![
                Cell::from(format!(
                    "{}:{}",
                    conn.src_addr,
                    conn.src_port.unwrap_or(0)
                )),
                Cell::from(format!(
                    "{}:{}",
                    conn.dst_addr,
                    conn.dst_port.unwrap_or(0)
                )),
                Cell::from(conn.protocol.as_str().to_string()),
                Cell::from(process_name),
                Cell::from(format_bytes(conn.bytes_sent)),
                Cell::from(format_bytes(conn.bytes_received)),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        &[
            Constraint::Length(22),
            Constraint::Length(22),
            Constraint::Length(8),
            Constraint::Length(20),
            Constraint::Length(12),
            Constraint::Length(12),
        ],
    )
    .header(
        Row::new(vec!["Source", "Destination", "Protocol", "Process", "Sent", "Received"])
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .bottom_margin(1),
    )
    .block(Block::default().borders(Borders::ALL).title("Connections"))
    .style(Style::default().fg(Color::White));

    f.render_widget(table, area);
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB/s", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB/s", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB/s", bytes as f64 / KB as f64)
    } else {
        format!("{} B/s", bytes)
    }
}
