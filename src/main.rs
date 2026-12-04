use clap::Parser;
use thiserror::Error;

mod game;
mod wordlist;

/// Errors that may occur while running the application.
#[derive(Error, Debug)]
#[error("{0}")]
enum Error {
    /// An error occured while trying to run the game itself.
    GameError(#[from] game::Error),

    /// An error occured while trying to handle the wordlist.
    WordlistError(#[from] wordlist::Error),
}

/// Command-line arguments for the application.
#[derive(Parser, Debug)]
#[command(version, about, name = "Hangman")]
struct Cli {
    /// Number of starting lives
    #[arg(short, long, default_value_t = 7)]
    lives: u8,

    /// Specify a minimum wordlength for the secret word
    #[arg(short, long)]
    min: Option<usize>,

    /// Specify a maximum wordlength for the secret word
    #[arg(short = 'M', long)]
    max: Option<usize>,
}

/// Runs the application.
#[tokio::main]
async fn main() {
    let args = Cli::parse();

    let runner = async || -> Result<(), Error> {
        let secret_word = wordlist::get_random_word(args.min, args.max).await?;
        game::play_hangman(secret_word, args.lives)?;
        Ok(())
    };

    if let Err(e) = runner().await {
        eprintln!("\x1b[91;1merror:\x1b[0m {e}");
    }
}
