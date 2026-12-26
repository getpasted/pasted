use super::super::*;
use super::common::cli_input_error;
use pasted_lib::db::agent_share::Scope;

fn usage() -> rusqlite::Error {
    cli_input_error(
        "Usage: pasted agent export <new-file.json> (--ids ID,... | --bin ID) --yes [--json]"
            .into(),
    )
}

fn share_error(code: String) -> rusqlite::Error {
    let message = match code.as_str() {
        "agent_share_limit" => "Select up to 100 distinct clips and at most 256 KiB of JSON.",
        "agent_share_path" => "Choose a new JSON file in a writable folder.",
        _ => "No eligible text is available for this selection.",
    };
    cli_input_error(message.into())
}

pub(crate) fn run(args: &[String], db_path: PathBuf) -> Result<()> {
    let mut args = args.iter().skip(2).map(String::as_str);
    if args.next() != Some("export") {
        return Err(usage());
    }
    let path = args
        .next()
        .filter(|path| !path.starts_with('-') && path.ends_with(".json"))
        .ok_or_else(usage)?;
    let mut scope = None;
    let mut approved = false;
    let mut json = false;
    while let Some(arg) = args.next() {
        match arg {
            "--ids" if scope.is_none() => {
                let ids = args
                    .next()
                    .ok_or_else(usage)?
                    .split(',')
                    .map(|v| v.parse().map_err(|_| usage()))
                    .collect::<Result<Vec<i64>>>()?;
                scope = Some(Scope::ClipIds(ids));
            }
            "--bin" if scope.is_none() => {
                let id = args
                    .next()
                    .ok_or_else(usage)?
                    .parse()
                    .map_err(|_| usage())?;
                scope = Some(Scope::BinId(id));
            }
            "--yes" if !approved => approved = true,
            "--json" if !json => json = true,
            _ => return Err(usage()),
        }
    }
    if !approved {
        return Err(usage());
    }
    let db = DbState::new(db_path)?;
    let snapshot = db
        .agent_snapshot(&scope.ok_or_else(usage)?)
        .map_err(share_error)?;
    snapshot.save(Path::new(path)).map_err(share_error)?;
    let count = snapshot.clips.len();
    if json {
        println!(
            "{}",
            serde_json::json!({"schemaVersion": 1, "count": count})
        );
    } else {
        println!("Shared text clips: {count}");
    }
    Ok(())
}
