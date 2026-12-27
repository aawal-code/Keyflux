//! Persistent settings transactions. Volatile lighting belongs to a separate transport path.
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};

use crate::{
    device,
    feature_io::WiredIo,
    protocol::{self, Region, SettingsPage, SettingsWrite},
};

#[derive(Clone, Copy, Debug)]
pub struct LightingState {
    pub usb_release: u16,
    pub effect: u8,
    pub brightness: Option<u8>,
    pub writable: bool,
}

pub fn read_lighting() -> Result<LightingState> {
    let (_lease, mut io, usb_release) = device::open_wired_session()?;
    device::ensure_standard(&mut io)?;
    let page = io.read_settings()?;
    let brightness = page.brightness();
    Ok(LightingState {
        usb_release,
        effect: page.effect(),
        brightness,
        writable: usb_release == protocol::VERIFIED_USB_RELEASE
            && page.effect() == protocol::VERIFIED_EFFECT
            && brightness.is_some(),
    })
}

pub fn validate_restoring(backup: &Path) -> Result<()> {
    change_brightness(9, 8, backup, true)
}

pub fn set_brightness(expected: u8, target: u8, backup: &Path) -> Result<()> {
    change_brightness(expected, target, backup, false)
}

fn change_brightness(expected: u8, target: u8, backup: &Path, restore: bool) -> Result<()> {
    ensure!(
        expected <= 9 && target <= 9 && expected != target,
        "Choose a different brightness in the range 0–9"
    );
    let (_lease, mut io, release) = device::open_wired_session()?;
    ensure!(
        release == protocol::VERIFIED_USB_RELEASE,
        "USB revision {release:#06x} is outside the write allowlist"
    );
    let original = device::wired_snapshot(&mut io, release)?;
    let before = SettingsPage::parse(&original.banks["settings"])?;
    ensure!(
        before.brightness() == Some(expected),
        "The brightness changed or is unavailable. Read settings again"
    );
    let after = before.with_brightness(target)?;
    original
        .save(backup)
        .context("No hardware write attempted because the backup could not be saved")?;
    transact(&mut io, &before, &after, restore)
        .with_context(|| format!("Pre-write backup saved at {}", backup.display()))?;
    if restore {
        let restored = device::wired_snapshot(&mut io, release)
            .context("Reading all banks after restoration")?;
        ensure!(
            restored == original,
            "A bank differs from the pre-test backup at {}",
            backup.display()
        );
    }
    Ok(())
}

trait SettingsIo {
    fn read_settings(&mut self) -> Result<SettingsPage>;
    fn send_settings(&mut self, packet: &SettingsWrite) -> Result<()>;
}

impl SettingsIo for WiredIo {
    fn read_settings(&mut self) -> Result<SettingsPage> {
        SettingsPage::parse(&protocol::read(self, Region::Settings)?)
    }

    fn send_settings(&mut self, packet: &SettingsWrite) -> Result<()> {
        self.write_settings(packet)
    }
}

fn transact(
    io: &mut impl SettingsIo,
    before: &SettingsPage,
    after: &SettingsPage,
    restore: bool,
) -> Result<()> {
    let packet = SettingsWrite::brightness(before, after)?;
    ensure!(
        io.read_settings()? == *before,
        "Settings changed after the backup. No write attempted"
    );
    if let Err(change_error) = write_verified(io, &packet, after) {
        return match roll_back(io, before, after) {
            Ok(()) => {
                Err(change_error.context("Brightness change failed; original settings verified"))
            }
            Err(restore_error) => bail!(
                "Brightness change failed ({change_error:#}); restoration unverified ({restore_error:#}). Reconnect by USB and read settings before making further changes"
            ),
        };
    }
    if restore {
        roll_back(io, before, after).context("Restoration could not be verified")?;
    }
    Ok(())
}

fn roll_back(io: &mut impl SettingsIo, before: &SettingsPage, after: &SettingsPage) -> Result<()> {
    let observed = io.read_settings()?;
    if observed == *before {
        return Ok(());
    }
    ensure!(
        observed == *after,
        "Current settings differ from both expected pages; automatic restoration stopped"
    );
    let packet = SettingsWrite::brightness(after, before)?;
    write_verified(io, &packet, before)
}

fn write_verified(
    io: &mut impl SettingsIo,
    packet: &SettingsWrite,
    expected: &SettingsPage,
) -> Result<()> {
    io.send_settings(packet)?;
    ensure!(
        io.read_settings()? == *expected,
        "Settings read-back did not match the intended page"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    struct Mock {
        page: SettingsPage,
        mode: Option<io::ErrorKind>,
        offline: bool,
        writes: usize,
        accept_before_error: bool,
    }

    impl SettingsIo for Mock {
        fn read_settings(&mut self) -> Result<SettingsPage> {
            ensure!(!self.offline, "Device disconnected");
            Ok(self.page.clone())
        }

        fn send_settings(&mut self, packet: &SettingsWrite) -> Result<()> {
            self.writes += 1;
            assert_eq!(&packet.bytes()[..8], &[6, 4, 0, 0, 1, 0, 0x80, 0]);
            assert!(packet.bytes()[136..].iter().all(|byte| *byte == 0));
            if self.mode.is_none() || self.accept_before_error {
                self.page = SettingsPage::parse(&packet.bytes()[8..136])?;
            }
            if let Some(kind) = self.mode.take() {
                self.offline = kind == io::ErrorKind::NotConnected;
                return Err(io::Error::from(kind).into());
            }
            Ok(())
        }
    }

    fn setup() -> (Mock, SettingsPage, SettingsPage) {
        let mut bytes = [0; 128];
        bytes[10] = 11;
        bytes[78] = 9;
        bytes[126..].copy_from_slice(&[0x5a, 0xa5]);
        let before = SettingsPage::parse(&bytes).unwrap();
        let after = before.with_brightness(8).unwrap();
        (
            Mock {
                page: before.clone(),
                mode: None,
                offline: false,
                writes: 0,
                accept_before_error: true,
            },
            before,
            after,
        )
    }

    #[test]
    fn writes_and_restores_with_readback() {
        let (mut io, before, after) = setup();
        transact(&mut io, &before, &after, true).unwrap();
        assert_eq!(io.page, before);
        assert_eq!(io.writes, 2);
    }

    #[test]
    fn invalid_and_stale_changes_send_nothing() {
        let (mut io, before, after) = setup();
        assert!(before.with_brightness(10).is_err());
        let mut bytes = [0; 128];
        assert!(SettingsPage::parse(&bytes).is_err());
        bytes.copy_from_slice(&SettingsWrite::brightness(&before, &after).unwrap().bytes()[8..136]);
        bytes[20] = 1;
        let unrelated = SettingsPage::parse(&bytes).unwrap();
        assert!(transact(&mut io, &before, &unrelated, false).is_err());
        io.page = after.clone();
        assert!(transact(&mut io, &before, &after, false).is_err());
        assert_eq!(io.writes, 0);
    }

    #[test]
    fn timeout_or_interruption_after_acceptance_checks_state_before_restoring() {
        for kind in [io::ErrorKind::TimedOut, io::ErrorKind::Interrupted] {
            let (mut io, before, after) = setup();
            io.mode = Some(kind);
            let error = transact(&mut io, &before, &after, false).unwrap_err();
            assert!(format!("{error:#}").contains("original settings verified"));
            assert_eq!(io.page, before);
            assert_eq!(io.writes, 2);
        }
    }

    #[test]
    fn disconnect_after_acceptance_never_resends_blindly() {
        let (mut io, before, after) = setup();
        io.mode = Some(io::ErrorKind::NotConnected);
        let error = transact(&mut io, &before, &after, true).unwrap_err();
        assert!(format!("{error:#}").contains("restoration unverified"));
        assert_eq!(io.writes, 1);
    }

    #[test]
    fn timeout_without_a_change_does_not_cause_an_extra_write() {
        let (mut io, before, after) = setup();
        io.mode = Some(io::ErrorKind::TimedOut);
        io.accept_before_error = false;
        assert!(transact(&mut io, &before, &after, true).is_err());
        assert_eq!(io.page, before);
        assert_eq!(io.writes, 1);
    }
}
