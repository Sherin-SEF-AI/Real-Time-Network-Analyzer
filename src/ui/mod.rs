use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Row, Table},
    Frame, Terminal,
};
use std::io;
use std::time::Duration;

use crate::aggregator::{OverallStats, TrafficAggregator};
use crate::export;

pub enum ViewMode {
    ProcessView,
    ConnectionView,
    HelpView,
}

pub struct App {
    pub should_quit: bool,
    pub view_mode: ViewMode,
    pub selected_process: Option<usize>,
    pub scroll_offset: usize,
}

impl App {
    pub fn new() -> Self {
        Self {
            should_quit: false,
            view_mode: ViewMode::ProcessView,
            selected_process: None,
            scroll_offset: 0,
        }
    }

    pub fn on_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('1') => {
                self.view_mode = ViewMode::ProcessView;
                self.scroll_offset = 0;
            }
            KeyCode::Char('2') => {
                self.view_mode = ViewMode::ConnectionView;
                self.scroll_offset = 0;
            }
            KeyCode::Char('h') | KeyCode::F(1) => {
                self.view_mode = ViewMode::HelpView;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.scroll_offset = self.scroll_offset.saturating_add(1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.scroll_offset = self.scroll_offset.saturating_sub(1);
            }
            KeyCode::PageDown => {
                self.scroll_offset = self.scroll_offset.saturating_add(10);
            }
            KeyCode::PageUp => {
                self.scroll_offset = self.scroll_offset.saturating_sub(10);
            }
            KeyCode::Home => {
                self.scroll_offset = 0;
            }
            _ => {}
        }
    }
}

pub fn run_ui(aggregator: &TrafficAggregator) -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    // Main loop
    loop {
        terminal.draw(|f| ui(f, &app, aggregator))?;

        // Handle input with timeout
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                app.on_key(key.code);
            }
        }

        if app.should_quit {
            break;
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}

fn ui<B: Backend>(f: &mut Frame, app: &App, aggregator: &TrafficAggregator) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(10),    // Main content
            Constraint::Length(3),  // Footer/help
        ])
        .split(f.area());

    // Render header
    render_header(f, chunks[0], aggregator);

    // Render main content based on view mode
    match app.view_mode {
        ViewMode::ProcessView => render_process_view(f, chunks[1], app, aggregator),
        ViewMode::ConnectionView => render_connection_view(f, chunks[1], app, aggregator),
        ViewMode::HelpView => render_help_view(f, chunks[1]),
    }

    // Render footer
    render_footer(f, chunks[2]);
}

fn render_header<B: Backend>(f: &mut Frame, area: Rect, aggregator: &TrafficAggregator) {
    let stats = aggregator.get_overall_stats();

    let text = vec![Line::from(vec![
        Span::styled("NetFlow ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw("| "),
        Span::styled("Connections: ", Style::default().fg(Color::Yellow)),
        Span::raw(format!("{} ", stats.total_connections)),
        Span::raw("| "),
        Span::styled("Up: ", Style::default().fg(Color::Green)),
        Span::raw(format!("{} ", export::format_bandwidth(stats.bandwidth_up))),
        Span::raw("| "),
        Span::styled("Down: ", Style::default().fg(Color::Red)),
        Span::raw(format!("{} ", export::format_bandwidth(stats.bandwidth_down))),
        Span::raw("| "),
        Span::styled("Packets: ", Style::default().fg(Color::Magenta)),
        Span::raw(format!("{}", stats.total_packets)),
    ])];

    let block = Block::default().borders(Borders::ALL).title("Overview");
    let paragraph = Paragraph::new(text).block(block);
    f.render_widget(paragraph, area);
}

fn render_process_view<B: Backend>(
    f: &mut Frame,
    area: Rect,
    app: &App,
    aggregator: &TrafficAggregator,
) {
    let process_stats = aggregator.get_process_stats();

    let header = Row::new(vec!["PID", "Name", "Connections", "Up", "Down", "Total"])
        .style(Style::default().fg(Color::Yellow))
        .bottom_margin(1);

    let rows: Vec<Row> = process_stats
        .iter()
        .skip(app.scroll_offset)
        .map(|stat| {
            Row::new(vec![
                stat.pid.to_string(),
                stat.name.clone(),
                stat.connections.len().to_string(),
                export::format_bandwidth(stat.bandwidth_up),
                export::format_bandwidth(stat.bandwidth_down),
                export::format_bandwidth(stat.total_bandwidth()),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        &[
            Constraint::Length(8),
            Constraint::Length(20),
            Constraint::Length(12),
            Constraint::Length(15),
            Constraint::Length(15),
            Constraint::Length(15),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Processes (sorted by bandwidth)"),
    )
    .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    f.render_widget(table, area);
}

fn render_connection_view<B: Backend>(
    f: &mut Frame,
    area: Rect,
    app: &App,
    aggregator: &TrafficAggregator,
) {
    let connections = aggregator.get_connections();

    let header = Row::new(vec![
        "Process",
        "Protocol",
        "Src",
        "Dst",
        "Sent",
        "Received",
    ])
    .style(Style::default().fg(Color::Yellow))
    .bottom_margin(1);

    let rows: Vec<Row> = connections
        .iter()
        .skip(app.scroll_offset)
        .map(|conn| {
            Row::new(vec![
                conn.process_name
                    .clone()
                    .unwrap_or_else(|| "Unknown".to_string()),
                conn.key.protocol.as_str().to_string(),
                format!("{}:{}", conn.key.src_ip, conn.key.src_port),
                format!("{}:{}", conn.key.dst_ip, conn.key.dst_port),
                export::format_bytes(conn.bytes_sent),
                export::format_bytes(conn.bytes_received),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        &[
            Constraint::Length(15),
            Constraint::Length(8),
            Constraint::Length(25),
            Constraint::Length(25),
            Constraint::Length(12),
            Constraint::Length(12),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Active Connections"),
    )
    .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    f.render_widget(table, area);
}

fn render_help_view<B: Backend>(f: &mut Frame, area: Rect) {
    let help_text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Navigation:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from("  ↑/k, ↓/j         - Scroll up/down"),
        Line::from("  PgUp/PgDn        - Page up/down"),
        Line::from("  Home             - Scroll to top"),
        Line::from(""),
        Line::from(vec![
            Span::styled("Views:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from("  1                - Process view"),
        Line::from("  2                - Connection view"),
        Line::from("  h, F1            - Help view (this screen)"),
        Line::from(""),
        Line::from(vec![
            Span::styled("Other:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from("  q                - Quit"),
        Line::from(""),
        Line::from(vec![
            Span::styled("Note:", Style::default().fg(Color::Cyan)),
            Span::raw(" This tool requires root/CAP_NET_RAW capability"),
        ]),
    ];

    let block = Block::default().borders(Borders::ALL).title("Help");
    let paragraph = Paragraph::new(help_text).block(block);
    f.render_widget(paragraph, area);
}

fn render_footer<B: Backend>(f: &mut Frame, area: Rect) {
    let text = vec![Line::from(vec![
        Span::styled("Keys: ", Style::default().fg(Color::Cyan)),
        Span::raw("[1] Processes  [2] Connections  [h] Help  [q] Quit  [↑↓] Scroll"),
    ])];

    let block = Block::default().borders(Borders::ALL);
    let paragraph = Paragraph::new(text).block(block);
    f.render_widget(paragraph, area);
}
