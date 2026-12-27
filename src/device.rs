use std::{collections::BTreeMap, fs::OpenOptions, io::Write, path::Path};

use anyhow::{Context, Result, bail, ensure};
use hidapi::HidApi;
use serde::Serialize;

use crate::{
    discovery::{self, Collection, Connection},
    protocol, receiver,
    runtime::Lease,
};

#[derive(Serialize)]
pub struct WiredSnapshot {
    schema_version: u8,
    pub model_identity: [u8; 6],
    pub usb_release: u16,
    pub banks: BTreeMap<&'static str, Vec<u8>>,
}

impl WiredSnapshot {
    pub fn selected_effect(&self) -> u8 {
        self.banks["settings"][10]
    }

    pub fn save(&self, destination: &Path) -> Result<()> {
        let serialized = serde_json::to_vec_pretty(self)?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)
            .with_context(|| format!("Creating {}", destination.display()))?;
        let result = output
            .write_all(&serialized)
            .and_then(|()| output.sync_all());
        drop(output);
        if let Err(error) = result {
            let cleanup = std::fs::remove_file(destination);
            bail!("Backup could not be saved: {error}. Incomplete file cleanup: {cleanup:?}");
        }
        Ok(())
    }
}

pub fn read_wired() -> Result<WiredSnapshot> {
    let _lease = Lease::Hardware
        .try_acquire()?
        .context("Another Keystone device query is in progress")?;
    let api = HidApi::new()?;
    let collections = discovery::inspect(&api, false);
    let collection = select_collection(&collections, Connection::Wired)?;
    let device = api.open_path(&collection.path)?;
    let mut transport = protocol::HidTransport::new(device);
    let identity = protocol::read(&mut transport, protocol::Region::Identity)?;
    ensure!(
        identity == protocol::STANDARD_IDENTITY,
        "Unrecognized model identity {identity:02x?}"
    );
    let mut banks = BTreeMap::new();
    for region in protocol::CONFIGURATION_REGIONS {
        let payload = protocol::read(&mut transport, region)
            .with_context(|| format!("Reading {}", region.name()))?;
        banks.insert(region.name(), payload);
    }
    Ok(WiredSnapshot {
        schema_version: 1,
        model_identity: protocol::STANDARD_IDENTITY,
        usb_release: collection.usb_release,
        banks,
    })
}

pub fn read_receiver() -> Result<Vec<u8>> {
    let _lease = Lease::Hardware
        .try_acquire()?
        .context("Another Keystone device query is in progress")?;
    let api = HidApi::new()?;
    let collections = discovery::inspect(&api, false);
    let collection = select_collection(&collections, Connection::Receiver)?;
    let device = api.open_path(&collection.path)?;
    receiver::settings(&device)
}

fn select_collection(collections: &[Collection], connection: Connection) -> Result<&Collection> {
    let mut matching = collections.iter().filter(|collection| {
        collection.connection == connection && collection.configuration_interface()
    });
    let collection = matching
        .next()
        .with_context(|| format!("No matching {connection:?} configuration collection"))?;
    ensure!(
        matching.next().is_none(),
        "Multiple {connection:?} configuration collections matched. Connect one compatible keyboard or receiver."
    );
    Ok(collection)
}
