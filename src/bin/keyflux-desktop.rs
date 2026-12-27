#![windows_subsystem = "windows"]

use std::{
    sync::mpsc,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Result, ensure};
use hidapi::HidApi;
use keyflux::{
    device,
    discovery::{self, Connection},
    runtime,
};
use slint::ComponentHandle;

slint::include_modules!();

#[derive(Clone, Copy)]
enum Job {
    Refresh,
    ReadWired,
    ReadReceiver,
    Backup(Connection),
}

enum Outcome {
    Inventory(usize, usize),
    Status(String),
}

fn execute(job: Job) -> Result<Outcome> {
    match job {
        Job::Refresh => {
            let api = HidApi::new()?;
            let mut wired = 0;
            let mut receiver = 0;
            for collection in discovery::inspect(&api, false) {
                if collection.configuration_interface() {
                    match collection.connection {
                        Connection::Wired => wired += 1,
                        Connection::Receiver => receiver += 1,
                    }
                }
            }
            Ok(Outcome::Inventory(wired, receiver))
        }
        Job::ReadWired => {
            let snapshot = device::read_wired()?;
            Ok(Outcome::Status(format!(
                "Standard F75 verified. Read all five configuration banks over USB. Lighting effect {}.",
                snapshot.selected_effect()
            )))
        }
        Job::ReadReceiver => {
            let settings = device::read_receiver()?;
            Ok(Outcome::Status(format!(
                "Keyboard responded over 2.4 GHz. Read {} settings bytes. Lighting effect {}.",
                settings.len(),
                settings[10]
            )))
        }
        Job::Backup(connection) => {
            let folder = runtime::app_data()?.join("Backups");
            let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
            std::fs::create_dir_all(&folder)?;
            let path = match connection {
                Connection::Wired => {
                    let path = folder.join(format!("F75-wired-{timestamp}.json"));
                    device::read_wired()?.save(&path)?;
                    path
                }
                Connection::Receiver => {
                    let path = folder.join(format!("F75-receiver-{timestamp}.json"));
                    device::read_receiver_snapshot()?.save(&path)?;
                    path
                }
            };
            Ok(Outcome::Status(format!(
                "Backup saved to {}",
                path.display()
            )))
        }
    }
}

fn inventory_state(count: usize, wired: bool) -> &'static str {
    match (count, wired) {
        (0, true) => "Keyboard not detected over USB",
        (0, false) => "Receiver not detected",
        (1, true) => "Configuration interface detected",
        (1, false) => "Receiver detected",
        (_, true) => "Multiple candidate keyboards detected",
        (_, false) => "Multiple receivers detected",
    }
}

fn submit(ui: &DeviceWindow, jobs: &mpsc::Sender<Job>, job: Job) {
    if ui.get_busy() {
        return;
    }
    match jobs.send(job) {
        Ok(()) => {
            ui.set_busy(true);
            ui.set_status(
                match job {
                    Job::Refresh => "Scanning connected HID devices…",
                    Job::ReadWired => "Reading wired configuration…",
                    Job::ReadReceiver => "Waiting for the keyboard to respond…",
                    Job::Backup(_) => "Reading the keyboard and saving a backup…",
                }
                .into(),
            );
        }
        Err(_) => ui.set_status("The device worker has stopped.".into()),
    }
}

fn main() -> Result<()> {
    let Some(_instance) = runtime::Lease::Desktop.try_acquire()? else {
        return Ok(());
    };
    let ui = DeviceWindow::new()?;
    ui.invoke_apply_theme();
    let weak = ui.as_weak();
    let (jobs, pending) = mpsc::channel::<Job>();
    let worker = thread::Builder::new()
        .name("keyflux-hid".into())
        .spawn(move || {
            for job in pending {
                let result = execute(job);
                let posted = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_busy(false);
                    match result {
                        Ok(Outcome::Inventory(wired, receiver)) => {
                            ui.set_wired_state(inventory_state(wired, true).into());
                            ui.set_receiver_state(inventory_state(receiver, false).into());
                            ui.set_wired_ready(wired == 1);
                            ui.set_receiver_ready(receiver == 1);
                            ui.set_status("Device list refreshed.".into());
                        }
                        Ok(Outcome::Status(message)) => ui.set_status(message.into()),
                        Err(error) => ui.set_status(format!("{error:#}").into()),
                    }
                });
                if posted.is_err() {
                    break;
                }
            }
        })?;
    let callback = |job| {
        let weak = ui.as_weak();
        let jobs = jobs.clone();
        move || {
            if let Some(ui) = weak.upgrade() {
                submit(&ui, &jobs, job);
            }
        }
    };
    ui.on_refresh(callback(Job::Refresh));
    ui.on_probe_wired(callback(Job::ReadWired));
    ui.on_probe_receiver(callback(Job::ReadReceiver));
    ui.on_backup_wired(callback(Job::Backup(Connection::Wired)));
    ui.on_backup_receiver(callback(Job::Backup(Connection::Receiver)));
    submit(&ui, &jobs, Job::Refresh);
    let result = ui.run();
    drop(ui);
    drop(jobs);
    ensure!(
        worker.join().is_ok(),
        "Device worker terminated unexpectedly"
    );
    Ok(result?)
}
