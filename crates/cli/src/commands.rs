use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use partgeist_core::jobs::Listeners;
use partgeist_core::models::{AnalysisDecision, ItemDraft, Job, JobKind, JobOutput, JobStatus};
use partgeist_core::paths::Paths;
use partgeist_core::Partgeist;

const USAGE: &str = "usage: partgeist [--data-dir DIR] <command>
  analyze <image>... [--save]  identify one part from 1+ photos (--save: create the item + draw its blueprint)
  sketch <item-id>             (re)draw an item's SVG blueprint with Claude
  translate <item-id>          translate an item into the UI language from settings
  rewrite <item-id>            rewrite an item's text in the beginner style
  chat <item-id> <text>        chat about an item; streams the reply
  ask <question>               ask Claude across the whole catalogue
  search <query>               full-text search the catalogue
  categories                   print the category tree
  usage                        print Claude cost/token totals
  serve                        run the HTTP server for phones (PARTGEIST_LISTEN overrides the address)";

pub fn run(args: &[String]) -> Result<()> {
    let (paths, rest) = parse_data_dir(args)?;
    match rest.first().map(String::as_str) {
        Some("analyze") => analyze(paths, &rest[1..]),
        Some("sketch") => sketch(paths, &rest[1..]),
        Some("translate") => translate(paths, &rest[1..]),
        Some("rewrite") => rewrite(paths, &rest[1..]),
        Some("chat") => chat(paths, &rest[1..]),
        Some("ask") => ask(paths, &rest[1..]),
        Some("search") => search(paths, &rest[1..]),
        Some("categories") => categories(paths),
        Some("usage") => usage(paths),
        Some("serve") => serve(paths),
        _ => bail!("{USAGE}"),
    }
}

fn parse_data_dir(args: &[String]) -> Result<(Paths, Vec<String>)> {
    if args.first().map(String::as_str) == Some("--data-dir") {
        let dir = args.get(1).context("--data-dir needs a path")?;
        return Ok((Paths::at(&PathBuf::from(dir))?, args[2..].to_vec()));
    }
    Ok((Paths::default_root()?, args.to_vec()))
}

fn open_with_worker(paths: Paths) -> Result<Partgeist> {
    let listeners = Listeners {
        job: Arc::new(|job| eprintln!("job {} → {:?}", job.id, job.status)),
        // Repaint the last line of the streamed reply in place.
        delta: Arc::new(|d| eprint!("\r\x1b[2K{}", d.text.lines().last().unwrap_or_default())),
    };
    Ok(Partgeist::open(paths, listeners)?)
}

fn wait_for(app: &Partgeist, job: &Job) -> Result<Job> {
    loop {
        let j = app.job(&job.id)?;
        match j.status {
            JobStatus::Done => return Ok(j),
            JobStatus::Failed => bail!("job failed: {}", j.error.unwrap_or_default()),
            _ => std::thread::sleep(Duration::from_millis(400)),
        }
    }
}

fn print_cost(j: &Job) {
    println!(
        "cost ${:.4}, tokens in {} / out {}",
        j.cost_usd.unwrap_or(0.0),
        j.input_tokens.unwrap_or(0),
        j.output_tokens.unwrap_or(0)
    );
}

fn sketch(paths: Paths, args: &[String]) -> Result<()> {
    let Some(item_id) = args.first() else { bail!("sketch <item-id>") };
    let app = open_with_worker(paths)?;
    let job = wait_for(&app, &app.request_sketch(item_id)?)?;
    println!("blueprint: {}", app.item(item_id)?.sketch_path.unwrap_or_default());
    print_cost(&job);
    Ok(())
}

fn rewrite(paths: Paths, args: &[String]) -> Result<()> {
    let Some(item_id) = args.first() else { bail!("rewrite <item-id>") };
    let app = open_with_worker(paths)?;
    match app.request_rewrite(item_id)? {
        Some(job) => print_cost(&wait_for(&app, &job)?),
        None => println!("a rewrite is already running"),
    }
    let item = app.item(item_id)?;
    println!("{}\n\n{}\n\n{}", item.title, item.description, item.used_for.unwrap_or_default());
    Ok(())
}

fn translate(paths: Paths, args: &[String]) -> Result<()> {
    let Some(item_id) = args.first() else { bail!("translate <item-id>") };
    let app = open_with_worker(paths)?;
    match app.request_translation(item_id)? {
        Some(job) => print_cost(&wait_for(&app, &job)?),
        None => println!("nothing to translate (same language, cached, or in flight)"),
    }
    let item = app.item(item_id)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&item.display.unwrap_or(partgeist_core::models::ItemText {
            title: item.title,
            description: item.description,
            used_for: item.used_for,
        }))?
    );
    Ok(())
}

fn analyze(paths: Paths, args: &[String]) -> Result<()> {
    let save = args.iter().any(|a| a == "--save");
    let inputs: Vec<&String> = args.iter().filter(|a| *a != "--save").collect();
    if inputs.is_empty() {
        bail!("analyze <image>... [--save]")
    }
    let app = open_with_worker(paths)?;
    let photos = inputs.iter().map(|p| app.import_photo(&PathBuf::from(p))).collect::<Result<Vec<_>, _>>()?;
    let job = wait_for(&app, &app.start_analysis(&photos)?)?;
    println!("{}", serde_json::to_string_pretty(&job.output)?);
    print_cost(&job);
    if !save {
        return Ok(());
    }
    let Some(JobOutput::Analysis(proposal)) = job.output.clone() else { bail!("no proposal") };
    let decision = match proposal.existing_item_id.clone().or(proposal.local_match_id.clone()) {
        Some(item_id) => AnalysisDecision::Merge { item_id, quantity: 1 },
        None => AnalysisDecision::Create {
            draft: ItemDraft {
                title: proposal.title,
                part_number: proposal.part_number,
                category_id: app.category_for_path(&proposal.category_path)?.id,
                description: proposal.description,
                used_for: proposal.used_for,
                color: proposal.color,
                count: 1,
            },
        },
    };
    let item = app.resolve_analysis(&job.id, decision)?.context("nothing saved")?;
    println!("saved item {} — {} (×{})", item.id, item.title, item.count);
    if let Some(sketch) = app.recent_jobs(5)?.into_iter().find(|j| j.kind == JobKind::Sketch) {
        let sketch = wait_for(&app, &sketch)?;
        println!("blueprint: {}", app.item(&item.id)?.sketch_path.unwrap_or_default());
        print_cost(&sketch);
    }
    Ok(())
}

fn chat(paths: Paths, args: &[String]) -> Result<()> {
    let Some(item_id) = args.first() else { bail!("chat <item-id> <text>") };
    let app = open_with_worker(paths)?;
    let job = wait_for(&app, &app.send_chat(item_id, &args[1..].join(" "))?)?;
    eprintln!();
    if let Some(reply) = app.chat_messages(item_id)?.last() {
        println!("{}", reply.body);
    }
    print_cost(&job);
    Ok(())
}

fn ask(paths: Paths, args: &[String]) -> Result<()> {
    let app = open_with_worker(paths)?;
    let job = wait_for(&app, &app.ask_catalogue(&args.join(" "))?)?;
    if let Some(JobOutput::Ask { answer, item_ids, .. }) = &job.output {
        println!("{answer}\n\nitems: {}", item_ids.join(", "));
    }
    print_cost(&job);
    Ok(())
}

fn search(paths: Paths, args: &[String]) -> Result<()> {
    let app = Partgeist::open_without_worker(paths)?;
    for hit in app.search(&args.join(" "))? {
        println!("{:<38} ×{:<4} {}", hit.title, hit.count, hit.excerpt);
    }
    Ok(())
}

fn categories(paths: Paths) -> Result<()> {
    let app = Partgeist::open_without_worker(paths)?;
    let cats = app.categories()?;
    for root in cats.iter().filter(|c| c.parent_id.is_none()) {
        println!("{} ({})", root.name, root.item_count);
        for child in cats.iter().filter(|c| c.parent_id.as_deref() == Some(&root.id)) {
            println!("  {} ({})", child.name, child.item_count);
        }
    }
    Ok(())
}

fn usage(paths: Paths) -> Result<()> {
    let u = Partgeist::open_without_worker(paths)?.usage()?;
    println!("{} jobs, ${:.4}, {} in / {} out tokens", u.jobs, u.cost_usd, u.input_tokens, u.output_tokens);
    Ok(())
}

/// Headless server with its own job worker: for a Mac that runs without the desktop app.
fn serve(paths: Paths) -> Result<()> {
    let hub = partgeist_server::EventHub::new();
    let core = Arc::new(Partgeist::open(paths, hub.listeners())?);
    let addr = partgeist_server::listen_addr().context("bad listen address")?;
    partgeist_server::serve(core, hub, addr)?;
    Ok(())
}
