use std::{env, path::Path};

use anyhow::{Result, bail};
use hidapi::HidApi;
use keystone::{device, discovery};

fn main() {
    if let Err(error) = run() {
        eprintln!("Keystone: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [command] if command == "inspect" => inspect(false),
        [command, option] if command == "inspect" && option == "--descriptors" => inspect(true),
        [command] if command == "probe-wired" => probe_wired(None),
        [command, path] if command == "backup-wired" => probe_wired(Some(Path::new(path))),
        [command] if command == "probe-receiver" => {
            let settings = device::read_receiver()?;
            println!(
                "Receiver settings: {} bytes validated. Selected effect: {}",
                settings.len(),
                settings[10]
            );
            Ok(())
        }
        [] => {
            println!(
                "Keystone HID diagnostics\n\n  inspect [--descriptors]\n  probe-wired\n  probe-receiver\n  backup-wired <new-file.json>"
            );
            Ok(())
        }
        _ => bail!("Unknown command. Run keystone for usage."),
    }
}

fn inspect(descriptors: bool) -> Result<()> {
    let api = HidApi::new()?;
    println!(
        "{}",
        serde_json::to_string_pretty(&discovery::inspect(&api, descriptors))?
    );
    Ok(())
}

fn probe_wired(destination: Option<&Path>) -> Result<()> {
    let snapshot = device::read_wired()?;
    println!(
        "Standard AULA F75 identity: {:02x?}",
        snapshot.model_identity
    );
    for (name, payload) in &snapshot.banks {
        println!("{name}: {} bytes validated", payload.len());
    }
    if let Some(destination) = destination {
        snapshot.save(destination)?;
        println!(
            "Wired configuration backup saved to {}",
            destination.display()
        );
    }
    Ok(())
}
