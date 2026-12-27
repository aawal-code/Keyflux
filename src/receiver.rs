use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};

const REPORT_SIZE: usize = 20;
const CHUNK_SIZE: usize = 14;
const REPORT_ID: u8 = 0x13;

#[derive(Clone, Copy)]
pub enum Bank {
    Settings,
    Palette,
}

impl Bank {
    fn layout(self) -> (u8, usize, Option<usize>) {
        match self {
            Self::Settings => (0x44, 128, Some(126)),
            Self::Palette => (0x49, 490, None),
        }
    }
}

fn checksum(frame: &[u8]) -> u8 {
    frame.iter().copied().fold(0, u8::wrapping_add)
}

fn request(bank: Bank) -> [u8; REPORT_SIZE] {
    let mut frame = [0; REPORT_SIZE];
    frame[..3].copy_from_slice(&[REPORT_ID, bank.layout().0, 1]);
    frame[19] = checksum(&frame[..19]);
    frame
}

fn append(bank: Bank, payload: &mut Vec<u8>, frame: &[u8]) -> Result<bool> {
    let (command, length, marker) = bank.layout();
    if !frame.starts_with(&[REPORT_ID, command]) || frame == request(bank) {
        return Ok(false);
    }
    ensure!(
        frame.len() == REPORT_SIZE,
        "Unexpected receiver report length"
    );
    ensure!(
        checksum(&frame[..19]) == frame[19],
        "Receiver checksum mismatch"
    );
    ensure!(
        payload.len() < length,
        "Receiver bank transfer is already complete"
    );
    let expected_index = payload.len() / CHUNK_SIZE;
    ensure!(
        frame[2] as usize == length.div_ceil(CHUNK_SIZE) && frame[3] as usize == expected_index,
        "Unexpected receiver fragment {}/{}",
        frame[3],
        frame[2]
    );
    let size = CHUNK_SIZE.min(length - payload.len());
    ensure!(
        frame[4] as usize == size,
        "Unexpected receiver fragment payload size"
    );
    payload.extend_from_slice(&frame[5..5 + size]);
    if payload.len() < length {
        return Ok(false);
    }
    if let Some(marker) = marker {
        ensure!(
            payload[marker..marker + 2] == [0x5a, 0xa5],
            "Receiver configuration marker missing"
        );
    }
    Ok(true)
}

pub fn read(device: &hidapi::HidDevice, bank: Bank) -> Result<Vec<u8>> {
    let (command, length, _) = bank.layout();
    let sent = device
        .write(&request(bank))
        .context("Sending receiver read selector failed")?;
    ensure!(sent == REPORT_SIZE, "Incomplete receiver request");
    let deadline = Instant::now() + Duration::from_millis(1500);
    let mut payload = Vec::with_capacity(length);
    let mut frame = [0; REPORT_SIZE];
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let count = device.read_timeout(&mut frame, left.as_millis().max(1) as i32)?;
        if append(bank, &mut payload, &frame[..count])? {
            return Ok(payload);
        }
    }
    anyhow::bail!(
        "Timed out reading receiver bank {command:#04x} ({} of {length} bytes)",
        payload.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_and_fragment_validation() {
        let bank = Bank::Settings;
        let request = request(bank);
        assert_eq!(request[..5], [0x13, 0x44, 1, 0, 0]);
        assert_eq!(request[19], 0x58);
        let mut payload = Vec::new();
        assert!(!append(bank, &mut payload, &request).unwrap());
        for index in 0..10 {
            let mut frame = [0; REPORT_SIZE];
            let last = index == 9;
            frame[..5].copy_from_slice(&[0x13, 0x44, 10, index as u8, if last { 2 } else { 14 }]);
            if last {
                frame[5..7].copy_from_slice(&[0x5a, 0xa5]);
            }
            frame[19] = checksum(&frame[..19]);
            let mut corrupt = frame;
            corrupt[19] ^= 1;
            assert!(append(bank, &mut payload, &corrupt).is_err());
            assert_eq!(append(bank, &mut payload, &frame).unwrap(), last);
        }
        assert_eq!(payload.len(), 128);
    }

    #[test]
    fn palette_requires_35_full_indexed_fragments() {
        let bank = Bank::Palette;
        let request = request(bank);
        assert_eq!(request[..5], [0x13, 0x49, 1, 0, 0]);
        assert_eq!(request[19], 0x5d);
        let mut payload = Vec::new();
        for index in 0..35 {
            let mut frame = [0; REPORT_SIZE];
            let last = index == 34;
            frame[..5].copy_from_slice(&[0x13, 0x49, 35, index as u8, 14]);
            frame[19] = checksum(&frame[..19]);
            if last {
                let mut wrong_index = frame;
                wrong_index[3] -= 1;
                wrong_index[19] = checksum(&wrong_index[..19]);
                assert!(append(bank, &mut payload, &wrong_index).is_err());
            }
            assert_eq!(append(bank, &mut payload, &frame).unwrap(), last);
        }
        assert_eq!(payload.len(), 490);
    }
}
