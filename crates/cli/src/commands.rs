use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use partgeist_core::models::JobStatus;
use partgeist_core::paths::Paths;
use partgeist_core::Partgeist;

const USAGE: &str = "usage: partgeist [--data-dir DIR] <command>
  sketch <image> <out.png>     draw the blueprint for a photo (no Claude)
  analyze <image>              import a photo, identify it, print the proposal
  search <query>               full-text search the catalogue
  categories                   print the category tree
  usage                        print Claude cost/token totals";

pub fn run(args: &[String]) -> Result<()> {
    let (paths, rest) = parse_data_dir(args)?;
    match rest.first().map(String::as_str) {
        Some("sketch") => sketch(&rest[1..]),
        Some("analyze") => analyze(paths, &rest[1..]),
        Some("search") => search(paths, &rest[1..]),
        Some("categories") => categories(paths),
        Some("usage") => usage(paths),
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

fn sketch(args: &[String]) -> Result<()> {
    let [input, output] = args else { bail!("sketch <image> <out.png>") };
    let img = image_open(input)?;
    partgeist_core::images::sketch(&img).save(output)?;
    println!("wrote {output}");
    Ok(())
}

fn image_open(path: &str) -> Result<image::DynamicImage> {
    Ok(image::ImageReader::open(path)?.with_guessed_format()?.decode()?)
}

fn analyze(paths: Paths, args: &[String]) -> Result<()> {
    let [input] = args else { bail!("analyze <image>") };
    let app = Partgeist::open(paths, Arc::new(|job| eprintln!("job {} → {:?}", job.id, job.status)))?;
    let image = app.import_photo(&PathBuf::from(input))?;
    println!("imported image {} (sketch: {})", image.id, image.sketch_path);
    let job = app.start_analysis(&image.id)?;
    loop {
        let j = app.job(&job.id)?;
        match j.status {
            JobStatus::Done => {
                println!("{}", serde_json::to_string_pretty(&j.output)?);
                println!(
                    "cost ${:.4}, tokens in {} / out {}",
                    j.cost_usd.unwrap_or(0.0),
                    j.input_tokens.unwrap_or(0),
                    j.output_tokens.unwrap_or(0)
                );
                return Ok(());
            }
            JobStatus::Failed => bail!("analysis failed: {}", j.error.unwrap_or_default()),
            _ => std::thread::sleep(Duration::from_millis(500)),
        }
    }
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
