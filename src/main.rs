use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "tachinha",
    author = "Lumen Pink",
    version,
    about = "Motor Canônico SSG para ecossistema Gosplan e GOST"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Compila o site estático a partir da documentação
    Build {
        /// Diretório raiz do repositório
        #[arg(short, long, default_value = ".")]
        input: PathBuf,

        /// Diretório de saída dos artefatos estáticos
        #[arg(short, long, default_value = "dist/site")]
        output: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command.unwrap_or(Commands::Build {
        input: PathBuf::from("."),
        output: PathBuf::from("dist/site"),
    }) {
        Commands::Build { input, output } => {
            println!("★ [TACHINHA] Compilando site estático...");
            match tachinha::build_site(&input, &output) {
                Ok(count) => {
                    println!(
                        "✓ Sucesso: {} documento(s) compilado(s) em {}",
                        count,
                        output.display()
                    );
                }
                Err(e) => {
                    eprintln!("✗ Erro de compilação: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}
