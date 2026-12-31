//! Debug tool: run the real search without the UI.
//!
//!   cargo run -p cast-cli -- saf      # ranked matches for "saf"
//!   cargo run -p cast-cli             # just index stats
//!
//! Files come from the home folder and `[files]` in the settings file.

use std::time::Instant;

use cast_commands::CommandLanguage;
use cast_config::{default_settings_path, load_settings};
use cast_engine::{SearchEngine, SearchHit};
use cast_indexing::{FileScanOptions, scan_files};

const RESULT_LIMIT: usize = 20;

fn main() {
    let query = std::env::args().skip(1).collect::<Vec<_>>().join(" ");

    let started = Instant::now();
    let mut engine = SearchEngine::from_installed_apps();
    println!("indexed {} apps in {:?}", engine.app_count(), started.elapsed());

    let settings = default_settings_path().and_then(|path| load_settings(&path).ok()).unwrap_or_default();
    engine.set_aliases(settings.aliases.iter().map(|(alias, target)| (alias.as_str(), target.as_str())));
    let files = &settings.files;
    let started = Instant::now();
    let options = FileScanOptions::new(&files.extra_paths(), &files.skipped_paths(), files.scan_depth());
    let scan = scan_files(&options);
    engine.set_files(scan.entries);
    println!("indexed {} files in {:?} (unreadable: {:?})", engine.file_count(), started.elapsed(), scan.unreadable_roots);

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
            SearchHit::InstallPlugin(offer) => println!("  {:<32} install in Cast", offer.name),
            SearchHit::Update(update) => println!("  {:<32} {:<12} update in Cast", update.name, update.version),
            SearchHit::Plugin(cmd) => println!("  {:<32} {:<12} {}", cmd.name, "plugin", cmd.app.name),
            SearchHit::Command(id) => println!("  {:<32} {:<12} {}", id.spec().en.name, "command", id.spec().en.description),
            SearchHit::Text(text) => println!("  {:<32} {:<12}", cast_engine::text_title(&text), "text"),
            SearchHit::Calculation(calc) => println!("  = {:<30} {:<12} copies {}", calc.display, "calculator", calc.raw),
            SearchHit::File(file) => {
                let kind = if file.is_folder { "folder" } else { "file" };
                println!("  {:<32} {:<12} {}", file.name, kind, file.path.display());
            }
            SearchHit::Scope(scope) => println!("  {:<32} {:<12}", scope.keyword(), "prefix"),
            SearchHit::OpenUrl(url) => println!("  {:<32} {:<12}", url, "open link"),
            SearchHit::WebSearch(query) => println!("  {:<32} {:<12}", query, "web search"),
        }
    }
}
