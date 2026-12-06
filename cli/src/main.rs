//! Debug tool: run the real search without the UI.
//!
//!   cargo run -p cast-cli -- saf      # ranked matches for "saf"
//!   cargo run -p cast-cli             # just index stats

use std::time::Instant;

use cast_commands::CommandLanguage;
use cast_engine::{SearchEngine, SearchHit};

const RESULT_LIMIT: usize = 20;

fn main() {
    let query = std::env::args().skip(1).collect::<Vec<_>>().join(" ");

    let started = Instant::now();
    let engine = SearchEngine::from_installed_apps();
    println!("indexed {} apps in {:?}", engine.app_count(), started.elapsed());

    if query.is_empty() {
        return;
    }

    let started = Instant::now();
    let results = engine.search(&query, RESULT_LIMIT, CommandLanguage::En);
    println!("{} result(s) for {query:?} in {:?}", results.len(), started.elapsed());
    for hit in results {
        match hit {
            SearchHit::App(app) => {
                let version = app.version.as_deref().unwrap_or("-");
                println!("  {:<32} {:<12} {}", app.name, version, app.path.display());
            }
            SearchHit::Command(id) => println!("  {:<32} {:<12} {}", id.spec().en.name, "command", id.spec().en.description),
            SearchHit::Calculation(calc) => println!("  = {:<30} {:<12} copies {}", calc.display, "calculator", calc.raw),
        }
    }
}
