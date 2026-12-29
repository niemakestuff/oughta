//! Command-line definitions.

use clap::{Parser, Subcommand, ValueEnum};

/// You say what ought to be true. Your agents keep it true.
#[derive(Debug, Parser)]
#[command(
    name = "oughta",
    bin_name = "oughta",
    version,
    about = "A tool for AI agents: one source of truth for your project, from high-level requirements to concrete rules, each with a check that runs.",
    disable_help_subcommand = true,
    propagate_version = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// Each command's display name is `oughta`, so `oughta COMMAND --version` prints `oughta VERSION`.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Set up or update the project: a short questionnaire. Safe to re-run; only asks about
    /// what's missing or out of date
    #[command(
        display_name = "oughta",
        // After the options, so the help keeps its short form, one line per option.
        after_help = "Without a terminal it asks nothing and takes the defaults: creating a project, it adds the oughta section to AGENTS.md and sets up CI on GitHub Actions; run again, it leaves what it would ask about as it is. `--agents-md` and `--ci-setup` answer the questions, with or without a terminal."
    )]
    Init(InitArgs),
    /// Run cues; take readings for oughts whose cue fires
    #[command(display_name = "oughta")]
    Run(RunArgs),
    /// Run each rig's drill probe against mock data instead of the real subject
    #[command(display_name = "oughta")]
    Drill(DrillArgs),
    /// The ought tree: drift and last verdict of each concrete ought, and the derived verdict
    /// of each abstract one; runs nothing
    #[command(display_name = "oughta")]
    Status(StatusArgs),
    /// Make the lock match the spec and rigs, after running each rig's drill cases
    #[command(
        display_name = "oughta",
        after_help = "Under an ought it locks, or refuses on its drill cases, it adds a note for each doc of the project (a .md, .rst or .txt file) that the intent names by its path and the rig never reads: an ought about what a file says reads that file. An ought the targets select and already locked as it is gets `= already locked: NAME` with its notes. Notes never change what is locked or the exit code."
    )]
    Lock(LockArgs),
    /// Past readings
    #[command(display_name = "oughta")]
    History(HistoryArgs),
    /// Everything the tool explains about itself: commands, topics and error codes
    #[command(display_name = "oughta")]
    Help(HelpArgs),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum YesNo {
    Yes,
    No,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CiSetup {
    Github,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum Format {
    #[default]
    Human,
    Json,
}

/// A drift status as written on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
#[value(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DriftName {
    Ok,
    Wip,
    Missing,
    Stale,
    Modified,
    Broken,
    Orphan,
}

impl DriftName {
    pub fn as_str(self) -> &'static str {
        match self {
            DriftName::Ok => "OK",
            DriftName::Wip => "WIP",
            DriftName::Missing => "MISSING",
            DriftName::Stale => "STALE",
            DriftName::Modified => "MODIFIED",
            DriftName::Broken => "BROKEN",
            DriftName::Orphan => "ORPHAN",
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct InitArgs {
    /// Answer the AGENTS.md question without prompting
    #[arg(long, value_name = "yes|no")]
    pub agents_md: Option<YesNo>,
    /// Answer the CI question without prompting
    #[arg(long, value_name = "github|none")]
    pub ci_setup: Option<CiSetup>,
}

#[derive(Debug, clap::Args)]
pub struct RunArgs {
    /// Ought names; an abstract ought selects every concrete ought under it. None: every ought
    pub targets: Vec<String>,
    /// Don't run cues; run the probes directly
    #[arg(long)]
    pub skip_cue: bool,
    /// Also read oughts with these drift statuses (OK is always read). Allowed: MISSING, STALE,
    /// MODIFIED
    #[arg(long, value_name = "LIST", value_delimiter = ',', ignore_case = true)]
    pub drift: Vec<DriftName>,
    #[arg(long, value_enum, default_value_t)]
    pub format: Format,
    /// Show probe output and cue times for every ought
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, clap::Args)]
pub struct DrillArgs {
    /// Ought names; an abstract ought selects every concrete ought under it. None: every ought
    pub targets: Vec<String>,
    /// Also drill oughts with these drift statuses (OK is always drilled). Allowed: MISSING,
    /// STALE, MODIFIED
    #[arg(long, value_name = "LIST", value_delimiter = ',', ignore_case = true)]
    pub drift: Vec<DriftName>,
    #[arg(long, value_enum, default_value_t)]
    pub format: Format,
    /// Show output for every ought
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// Ought names to show. None: the whole spec
    pub targets: Vec<String>,
    /// Show only concrete oughts with these drift statuses (any of the seven; default: all),
    /// plus the abstract oughts above them; orphans are listed after the tree
    #[arg(long, value_name = "LIST", value_delimiter = ',', ignore_case = true)]
    pub drift: Vec<DriftName>,
    /// Show only N levels below each target
    #[arg(long, value_name = "N")]
    pub depth: Option<usize>,
    /// Also show intent and checked
    #[arg(short, long)]
    pub verbose: bool,
    #[arg(long, value_enum, default_value_t)]
    pub format: Format,
}

#[derive(Debug, clap::Args)]
pub struct LockArgs {
    /// Ought names to lock. None: every ought, and orphans are removed
    pub targets: Vec<String>,
}

#[derive(Debug, clap::Args)]
pub struct HistoryArgs {
    /// Ought names. None: every ought
    pub targets: Vec<String>,
    /// Last N readings
    #[arg(short = 'n', value_name = "N", default_value = "20")]
    pub n: std::num::NonZeroUsize,
    /// Timing stats per ought instead
    #[arg(long)]
    pub stats: bool,
    #[arg(long, value_enum, default_value_t)]
    pub format: Format,
}

#[derive(Debug, clap::Args)]
pub struct HelpArgs {
    /// A command, a topic (agents, rig, spec, contract, …), an error code (E0203), or `search`
    pub topic: Option<String>,
    /// After `search`: words to find in every command, topic and error code page, as one phrase
    /// in any letter case
    #[arg(required_if_eq("topic", "search"))]
    pub term: Vec<String>,
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/commands_exactly_seven/unit.rs"]
mod commands_exactly_seven;
