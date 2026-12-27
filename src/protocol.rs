use std::{thread, time::Duration};

use anyhow::{Context, Result, ensure};

const REPORT_BYTES: usize = 520;
const REPORT_ID: u8 = 6;
const HEADER_BYTES: usize = 8;
const MARKER: [u8; 2] = [0x5a, 0xa5];
pub const STANDARD_IDENTITY: [u8; 6] = [3, 0, 0, 0, 0, 0xcd];

#[derive(Debug, Clone, Copy)]
pub enum Region {
    Identity,
    Settings,
    Palette,
    BaseMap,
    FnMap,
    PerKeyColors,
}

pub const CONFIGURATION_REGIONS: [Region; 5] = [
    Region::Settings,
    Region::Palette,
    Region::BaseMap,
    Region::FnMap,
    Region::PerKeyColors,
];

impl Region {
    pub fn name(self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::Settings => "settings",
            Self::Palette => "palette",
            Self::BaseMap => "base_keymap",
            Self::FnMap => "fn_keymap",
            Self::PerKeyColors => "per_key_colors",
        }
    }

    fn spec(self) -> (u8, u8, u16, Option<usize>) {
        match self {
            Self::Identity => (0x82, 1, 6, None),
            Self::Settings => (0x84, 0, 128, Some(126)),
            Self::Palette => (0x8a, 0, 512, Some(506)),
            Self::BaseMap => (0x83, 0, 512, Some(510)),
            Self::FnMap => (0x83, 1, 512, Some(510)),
            Self::PerKeyColors => (0x86, 0, 378, None),
        }
    }

    fn header(self) -> [u8; HEADER_BYTES] {
        let (command, target, size, _) = self.spec();
        let [low, high] = size.to_le_bytes();
        [REPORT_ID, command, target, 0, 1, 0, low, high]
    }

    fn parse(self, packet: &[u8]) -> Result<&[u8]> {
        let (_, _, size, marker) = self.spec();
        let end = HEADER_BYTES + usize::from(size);
        ensure!(
            packet.len() == end || packet.len() == REPORT_BYTES,
            "Unexpected response size {}",
            packet.len()
        );
        ensure!(
            packet[..HEADER_BYTES] == self.header(),
            "Unexpected response header {:02x?}",
            &packet[..HEADER_BYTES]
        );
        let payload = &packet[HEADER_BYTES..end];
        if let Some(offset) = marker {
            ensure!(
                payload[offset..offset + 2] == MARKER,
                "Missing configuration bank marker"
            );
        }
        Ok(payload)
    }
}

pub trait FeatureTransport {
    fn exchange(
        &mut self,
        request: &[u8; REPORT_BYTES],
        reply: &mut [u8; REPORT_BYTES],
    ) -> Result<usize>;
}

pub struct HidTransport(hidapi::HidDevice);

impl HidTransport {
    pub fn new(device: hidapi::HidDevice) -> Self {
        Self(device)
    }
}

impl FeatureTransport for HidTransport {
    fn exchange(
        &mut self,
        request: &[u8; REPORT_BYTES],
        reply: &mut [u8; REPORT_BYTES],
    ) -> Result<usize> {
        let interval = Duration::from_millis(20);
        thread::sleep(interval);
        self.0
            .send_feature_report(request)
            .context("Sending read selector failed")?;
        thread::sleep(interval);
        reply[0] = REPORT_ID;
        self.0
            .get_feature_report(reply)
            .context("Reading feature reply failed")
    }
}

pub fn read(transport: &mut impl FeatureTransport, region: Region) -> Result<Vec<u8>> {
    let mut request = [0; REPORT_BYTES];
    request[..HEADER_BYTES].copy_from_slice(&region.header());
    let mut reply = [0; REPORT_BYTES];
    let count = transport.exchange(&request, &mut reply)?;
    ensure!(count <= reply.len(), "Transport returned an invalid size");
    Ok(region.parse(&reply[..count])?.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mock;

    impl FeatureTransport for Mock {
        fn exchange(
            &mut self,
            request: &[u8; REPORT_BYTES],
            reply: &mut [u8; REPORT_BYTES],
        ) -> Result<usize> {
            assert_eq!(request[..8], [6, 0x84, 0, 0, 1, 0, 0x80, 0]);
            assert!(request[8..].iter().all(|&byte| byte == 0));
            reply[..8].copy_from_slice(&request[..8]);
            reply[134..136].copy_from_slice(&[0x5a, 0xa5]);
            Ok(136)
        }
    }

    #[test]
    fn sends_only_settings_read_selector_and_accepts_compact_reply() {
        assert_eq!(read(&mut Mock, Region::Settings).unwrap().len(), 128);
    }

    #[test]
    fn rejects_wrong_layer_and_truncated_or_unmarked_responses() {
        let mut reply = [0; REPORT_BYTES];
        reply[..8].copy_from_slice(&[6, 0x83, 1, 0, 1, 0, 0, 2]);
        assert!(Region::FnMap.parse(&reply).is_err());
        reply[518..].copy_from_slice(&[0x5a, 0xa5]);
        assert!(Region::BaseMap.parse(&reply).is_err());
        assert!(Region::FnMap.parse(&reply[..519]).is_err());
        assert_eq!(Region::FnMap.parse(&reply).unwrap().len(), 512);
    }
}
