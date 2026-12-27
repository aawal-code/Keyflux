use std::{collections::BTreeMap, fs::File, path::Path};

use anyhow::{Context, Result, ensure};
use hidapi::{HidApi, HidDevice};
use serde::Serialize;

use crate::{
    discovery::{self, Collection, Connection},
    feature_io::WiredIo,
    protocol, receiver,
    runtime::Lease,
};

#[derive(Debug, PartialEq, Eq, Serialize)]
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
        save_snapshot(self, destination)
    }
}

#[derive(Serialize)]
pub struct ReceiverSnapshot {
    schema_version: u8,
    transport: Connection,
    receiver_usb_release: u16,
    pub banks: BTreeMap<&'static str, Vec<u8>>,
}

impl ReceiverSnapshot {
    pub fn save(&self, destination: &Path) -> Result<()> {
        save_snapshot(self, destination)
    }
}

fn save_snapshot(snapshot: &impl Serialize, destination: &Path) -> Result<()> {
    let directory = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut pending = tempfile::Builder::new()
        .prefix(".keyflux-")
        .tempfile_in(directory)
        .context("Creating temporary backup file")?;
    serde_json::to_writer_pretty(pending.as_file_mut(), snapshot)?;
    pending
        .as_file()
        .sync_all()
        .context("Flushing backup file")?;
    pending
        .persist_noclobber(destination)
        .map_err(|failure| failure.error)
        .with_context(|| format!("Saving backup to {}", destination.display()))?;
    Ok(())
}

pub fn read_wired() -> Result<WiredSnapshot> {
    let (_lease, device, usb_release) = open_configuration(Connection::Wired)?;
    let mut transport = protocol::HidTransport::new(device);
    wired_snapshot(&mut transport, usb_release)
}

pub(crate) fn ensure_standard(transport: &mut impl protocol::FeatureTransport) -> Result<()> {
    let identity = protocol::read(transport, protocol::Region::Identity)?;
    ensure!(
        identity == protocol::STANDARD_IDENTITY,
        "Unrecognized model identity {identity:02x?}"
    );
    Ok(())
}

pub(crate) fn wired_snapshot(
    transport: &mut impl protocol::FeatureTransport,
    usb_release: u16,
) -> Result<WiredSnapshot> {
    ensure_standard(transport)?;
    let mut banks = BTreeMap::new();
    for region in protocol::CONFIGURATION_REGIONS {
        let payload = protocol::read(transport, region)
            .with_context(|| format!("Reading {}", region.name()))?;
        banks.insert(region.name(), payload);
    }
    Ok(WiredSnapshot {
        schema_version: 1,
        model_identity: protocol::STANDARD_IDENTITY,
        usb_release,
        banks,
    })
}

pub fn read_receiver() -> Result<Vec<u8>> {
    let (_lease, device, _) = open_configuration(Connection::Receiver)?;
    receiver::read(&device, receiver::Bank::Settings)
}

pub fn read_receiver_snapshot() -> Result<ReceiverSnapshot> {
    let (_lease, device, receiver_usb_release) = open_configuration(Connection::Receiver)?;
    let settings =
        receiver::read(&device, receiver::Bank::Settings).context("Reading receiver settings")?;
    let palette =
        receiver::read(&device, receiver::Bank::Palette).context("Reading receiver palette")?;
    Ok(ReceiverSnapshot {
        schema_version: 1,
        transport: Connection::Receiver,
        receiver_usb_release,
        banks: BTreeMap::from([("settings", settings), ("palette", palette)]),
    })
}

pub(crate) fn open_wired_session() -> Result<(File, WiredIo, u16)> {
    let lease = hardware_lease()?;
    let api = HidApi::new()?;
    let collections = discovery::inspect(&api, false);
    let collection = select_collection(&collections, Connection::Wired)?;
    let device = WiredIo::open(&collection.path)?;
    Ok((lease, device, collection.usb_release))
}

fn hardware_lease() -> Result<File> {
    Lease::Hardware
        .try_acquire()?
        .context("Another Keyflux hardware operation is in progress")
}

fn open_configuration(connection: Connection) -> Result<(File, HidDevice, u16)> {
    let lease = hardware_lease()?;
    let api = HidApi::new()?;
    let collections = discovery::inspect(&api, false);
    let collection = select_collection(&collections, connection)?;
    let device = api.open_path(&collection.path)?;
    Ok((lease, device, collection.usb_release))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_is_complete_and_refuses_to_replace_an_existing_backup() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("snapshot.json");
        let original = serde_json::json!({"schema_version": 1, "banks": {"settings": [1, 2]}});
        save_snapshot(&original, &file).unwrap();
        assert!(save_snapshot(&serde_json::json!({"different": true}), &file).is_err());
        let stored: serde_json::Value = serde_json::from_reader(File::open(file).unwrap()).unwrap();
        assert_eq!(original, stored);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}
