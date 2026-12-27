use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};

const REPORT_SIZE: usize = 20;
const CHUNK_SIZE: usize = 14;
const SETTINGS_SIZE: usize = 128;
const CHUNKS: usize = SETTINGS_SIZE.div_ceil(CHUNK_SIZE);
const READ_HEADER: [u8; 2] = [0x13, 0x44];

fn checksum(frame: &[u8]) -> u8 {
    frame.iter().copied().fold(0, u8::wrapping_add)
}

fn settings_request() -> [u8; REPORT_SIZE] {
    let mut frame = [0; REPORT_SIZE];
    frame[..2].copy_from_slice(&READ_HEADER);
    frame[2] = 1;
    frame[19] = checksum(&frame[..19]);
    frame
}

fn append(payload: &mut Vec<u8>, frame: &[u8]) -> Result<bool> {
    if !frame.starts_with(&READ_HEADER) || frame == settings_request() {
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
        payload.len() < SETTINGS_SIZE,
        "Settings transfer is already complete"
    );
    let expected_index = payload.len() / CHUNK_SIZE;
    ensure!(
        frame[2] as usize == CHUNKS && frame[3] as usize == expected_index,
        "Unexpected receiver fragment {}/{}",
        frame[3],
        frame[2]
    );
    let size = CHUNK_SIZE.min(SETTINGS_SIZE - payload.len());
    ensure!(
        frame[4] as usize == size,
        "Unexpected receiver fragment payload size"
    );
    payload.extend_from_slice(&frame[5..5 + size]);
    if payload.len() < SETTINGS_SIZE {
        return Ok(false);
    }
    ensure!(
        payload[126..] == [0x5a, 0xa5],
        "Receiver configuration marker missing"
    );
    Ok(true)
}

pub fn settings(device: &hidapi::HidDevice) -> Result<Vec<u8>> {
    let sent = device
        .write(&settings_request())
        .context("Sending receiver read selector failed")?;
    ensure!(sent == REPORT_SIZE, "Incomplete receiver request");
    let deadline = Instant::now() + Duration::from_millis(1500);
    let mut payload = Vec::with_capacity(SETTINGS_SIZE);
    let mut frame = [0; REPORT_SIZE];
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let count = device.read_timeout(&mut frame, left.as_millis().max(1) as i32)?;
        if append(&mut payload, &frame[..count])? {
            return Ok(payload);
        }
    }
    anyhow::bail!(
        "Timed out reading receiver settings ({} of {SETTINGS_SIZE} bytes)",
        payload.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_and_fragment_validation() {
        let request = settings_request();
        assert_eq!(request[..5], [0x13, 0x44, 1, 0, 0]);
        assert_eq!(request[19], 0x58);
        let mut payload = Vec::new();
        assert!(!append(&mut payload, &request).unwrap());
        for index in 0..CHUNKS {
            let mut frame = [0; REPORT_SIZE];
            let last = index == CHUNKS - 1;
            frame[..5].copy_from_slice(&[0x13, 0x44, 10, index as u8, if last { 2 } else { 14 }]);
            if last {
                frame[5..7].copy_from_slice(&[0x5a, 0xa5]);
            }
            frame[19] = checksum(&frame[..19]);
            let mut corrupt = frame;
            corrupt[19] ^= 1;
            assert!(append(&mut payload, &corrupt).is_err());
            assert_eq!(append(&mut payload, &frame).unwrap(), last);
        }
        assert_eq!(payload.len(), SETTINGS_SIZE);
    }
}
