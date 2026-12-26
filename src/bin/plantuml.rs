use clap::{Args, Parser, Subcommand, ValueEnum};
use katana_render_plantuml::{
    DiagramKind, PlantUmlRenderer, PlantUmlRendererOps, PlantUmlThemeCatalog, RenderConfig,
    RenderContext, RenderInput, RenderPolicy, Renderer,
};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "krr",
    bin_name = "krr",
    version,
    about = "katana-render-runtime CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Plantuml {
        #[command(subcommand)]
        action: DiagramAction,
    },
}

#[derive(Subcommand)]
enum DiagramAction {
    Render {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        runtime: Option<PathBuf>,
        #[arg(long, long_help = PlantUmlThemeCatalog::HELP_TEXT)]
        theme: Option<String>,
        #[arg(long = "theme-from")]
        theme_from: Option<String>,
        #[arg(long = "theme-mode", value_enum)]
        theme_mode: Option<ThemeModeArg>,
        #[arg(long = "cache-dir")]
        cache_dir: Option<PathBuf>,
        #[command(flatten)]
        source_options: DiagramSourceOptions,
    },
}

#[derive(Debug, Default, Args)]
struct DiagramSourceOptions {
    #[arg(long, value_enum, default_value = "auto")]
    input_format: DiagramInputFormat,
    #[arg(long, requires_all = ["output", "attempt_token"])]
    render_attestation: Option<PathBuf>,
    #[arg(long, requires = "render_attestation")]
    attempt_token: Option<String>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum DiagramInputFormat {
    #[default]
    Auto,
    DiagramSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ThemeModeArg {
    Dark,
    Light,
}

impl ThemeModeArg {
    fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

fn main() {
    let result = match Cli::parse().command {
        Commands::Plantuml { action } => run(action),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[path = "plantuml/options.rs"]
mod options;
use options::{RenderInputFactory, validate_input_options};
#[path = "plantuml/rendering.rs"]
mod rendering;
use rendering::run;

const MIN_MARKDOWN_FENCE_MARKERS: usize = 3;

struct MarkdownFence {
    language: Option<&'static str>,
    marker: u8,
    length: usize,
}

struct MermaidMarkdownOps;

impl MermaidMarkdownOps {
    fn extract_for_languages(source: String, languages: &[&'static str]) -> String {
        let mut lines: Vec<&str> = Vec::new();
        let mut fence: Option<MarkdownFence> = None;
        for line in source.lines() {
            let Some(open) = &fence else {
                fence = Self::starts_block(line, languages);
                continue;
            };
            if Self::ends_block(line, open.marker, open.length) {
                if open.language.is_some() {
                    return lines.join("\n");
                }
                fence = None;
            } else if open.language.is_some() {
                lines.push(line);
            }
        }
        source
    }

    fn starts_block(line: &str, languages: &[&'static str]) -> Option<MarkdownFence> {
        let line = line.trim();
        let bytes = line.as_bytes();
        let marker = *bytes.first()?;
        if !matches!(marker, b'`' | b'~') {
            return None;
        }
        let length = bytes.iter().take_while(|it| **it == marker).count();
        if length < MIN_MARKDOWN_FENCE_MARKERS {
            return None;
        }
        let info = &line[length..];
        let tag = info.split_whitespace().next();
        Some(MarkdownFence {
            language: languages
                .iter()
                .copied()
                .find(|language| Some(*language) == tag),
            marker,
            length,
        })
    }

    fn ends_block(line: &str, marker: u8, min_count: usize) -> bool {
        let bytes = line.trim().as_bytes();
        bytes.len() >= min_count && bytes.iter().all(|byte| *byte == marker)
    }
}

struct PlantUmlMarkdownOps;

impl PlantUmlMarkdownOps {
    fn extract(source: String) -> String {
        MermaidMarkdownOps::extract_for_languages(source, &["plantuml"])
    }
}

#[cfg(test)]
#[path = "plantuml/tests.rs"]
mod tests;
