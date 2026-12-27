use std::{ffi::CStr, io, os::windows::ffi::OsStrExt, ptr};

use anyhow::{Result, anyhow, ensure};
use hidapi::{DeviceInfo, HidApi, MAX_REPORT_DESCRIPTOR_SIZE};
use serde::Serialize;
use windows_sys::Win32::{
    Devices::HumanInterfaceDevice::*,
    Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Connection {
    Wired,
    Receiver,
}

fn connection(vid: u16, pid: u16) -> Option<Connection> {
    match (vid, pid) {
        (0x258a, 0x010c) => Some(Connection::Wired),
        (0x3554, 0xfa09) => Some(Connection::Receiver),
        _ => None,
    }
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub max_bytes: u16,
    pub ids: Vec<u8>,
}

#[derive(Debug, Serialize)]
pub struct Reports {
    pub input: Report,
    pub output: Report,
    pub feature: Report,
}

#[derive(Debug, Serialize)]
pub struct Collection {
    pub connection: Connection,
    pub vid: u16,
    pub pid: u16,
    pub usb_release: u16,
    pub product: Option<String>,
    pub interface: i32,
    pub collection: Option<u8>,
    pub usage_page: u16,
    pub usage: u16,
    pub reports: Option<Reports>,
    pub reconstructed_descriptor_hex: Option<String>,
    pub metadata_error: Option<String>,
    #[serde(skip)]
    pub path: std::ffi::CString,
}

pub fn inspect(api: &HidApi, descriptors: bool) -> Vec<Collection> {
    let mut found: Vec<_> = api
        .device_list()
        .filter_map(|info| inspect_collection(api, info, descriptors))
        .collect();
    found.sort_by_key(|item| (item.vid, item.pid, item.interface, item.collection));
    found
}

fn inspect_collection(api: &HidApi, info: &DeviceInfo, descriptors: bool) -> Option<Collection> {
    let connection = connection(info.vendor_id(), info.product_id())?;
    let collection = info
        .path()
        .to_string_lossy()
        .to_ascii_lowercase()
        .split_once("&col")
        .and_then(|(_, suffix)| suffix.get(..2))
        .and_then(|hex| u8::from_str_radix(hex, 16).ok());
    let metadata = native_reports(info.path());
    let mut metadata_error = metadata.as_ref().err().map(ToString::to_string);
    let reconstructed_descriptor_hex = descriptors
        .then(|| {
            let mut bytes = [0; MAX_REPORT_DESCRIPTOR_SIZE];
            let result = info.open_device(api).and_then(|device| {
                let size = device.get_report_descriptor(&mut bytes)?;
                Ok(bytes[..size]
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect())
            });
            match result {
                Ok(descriptor) => Some(descriptor),
                Err(error) => {
                    let prior = metadata_error
                        .take()
                        .map(|text| format!("{text}. "))
                        .unwrap_or_default();
                    metadata_error = Some(format!("{prior}Descriptor: {error}"));
                    None
                }
            }
        })
        .flatten();
    Some(Collection {
        connection,
        vid: info.vendor_id(),
        pid: info.product_id(),
        usb_release: info.release_number(),
        product: info.product_string().map(str::to_owned),
        interface: info.interface_number(),
        collection,
        usage_page: info.usage_page(),
        usage: info.usage(),
        reports: metadata.ok(),
        reconstructed_descriptor_hex,
        metadata_error,
        path: info.path().to_owned(),
    })
}

impl Collection {
    pub fn configuration_interface(&self) -> bool {
        self.interface == 1
            && self
                .reports
                .as_ref()
                .is_some_and(|reports| match self.connection {
                    Connection::Wired => {
                        self.usage_page == 0xff00
                            && self.usage == 1
                            && report_matches(&reports.feature, 520, 6)
                    }
                    Connection::Receiver => {
                        self.usage_page == 0xff02
                            && self.usage == 2
                            && report_matches(&reports.input, 20, 0x13)
                            && report_matches(&reports.output, 20, 0x13)
                    }
                })
    }
}

fn report_matches(report: &Report, length: u16, id: u8) -> bool {
    report.max_bytes == length && report.ids.contains(&id)
}

fn native_reports(path: &CStr) -> Result<Reports> {
    let path = std::ffi::OsStr::new(path.to_str()?)
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    // Zero desired access opens metadata even on system-owned keyboard collections.
    let handle = unsafe {
        CreateFileW(
            path.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error().into());
    }
    let mut data = Default::default();
    let opened = unsafe { HidD_GetPreparsedData(handle, &mut data) };
    let error = io::Error::last_os_error();
    unsafe { CloseHandle(handle) };
    if opened == 0 {
        return Err(error.into());
    }
    let result = parse_reports(data);
    unsafe { HidD_FreePreparsedData(data) };
    result
}

fn parse_reports(data: PHIDP_PREPARSED_DATA) -> Result<Reports> {
    let mut caps = HIDP_CAPS::default();
    ensure!(
        unsafe { HidP_GetCaps(data, &mut caps) } == HIDP_STATUS_SUCCESS,
        "HID capability query failed"
    );
    let report = |kind, max_bytes, buttons, values| -> Result<Report> {
        let mut ids = Vec::new();
        let mut button_count: u16 = buttons;
        if button_count > 0 {
            let mut entries = vec![HIDP_BUTTON_CAPS::default(); usize::from(button_count)];
            let status =
                unsafe { HidP_GetButtonCaps(kind, entries.as_mut_ptr(), &mut button_count, data) };
            if status != HIDP_STATUS_SUCCESS {
                return Err(anyhow!("HID button capabilities failed ({status:#x})"));
            }
            ids.extend(
                entries
                    .iter()
                    .take(button_count.into())
                    .map(|entry| entry.ReportID),
            );
        }
        let mut value_count: u16 = values;
        if value_count > 0 {
            let mut entries = vec![HIDP_VALUE_CAPS::default(); usize::from(value_count)];
            let status =
                unsafe { HidP_GetValueCaps(kind, entries.as_mut_ptr(), &mut value_count, data) };
            if status != HIDP_STATUS_SUCCESS {
                return Err(anyhow!("HID value capabilities failed ({status:#x})"));
            }
            ids.extend(
                entries
                    .iter()
                    .take(value_count.into())
                    .map(|entry| entry.ReportID),
            );
        }
        ids.sort_unstable();
        ids.dedup();
        Ok(Report { max_bytes, ids })
    };
    Ok(Reports {
        input: report(
            HidP_Input,
            caps.InputReportByteLength,
            caps.NumberInputButtonCaps,
            caps.NumberInputValueCaps,
        )?,
        output: report(
            HidP_Output,
            caps.OutputReportByteLength,
            caps.NumberOutputButtonCaps,
            caps.NumberOutputValueCaps,
        )?,
        feature: report(
            HidP_Feature,
            caps.FeatureReportByteLength,
            caps.NumberFeatureButtonCaps,
            caps.NumberFeatureValueCaps,
        )?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_only_the_report_shape_observed_for_each_transport() {
        let report = |max_bytes, id: Option<u8>| Report {
            max_bytes,
            ids: id.into_iter().collect(),
        };
        let mut collection = Collection {
            connection: Connection::Wired,
            vid: 0x258a,
            pid: 0x010c,
            usb_release: 0x1100,
            product: None,
            interface: 1,
            collection: Some(6),
            usage_page: 0xff00,
            usage: 1,
            reports: Some(Reports {
                input: report(8, Some(6)),
                output: report(0, None),
                feature: report(520, Some(6)),
            }),
            reconstructed_descriptor_hex: None,
            metadata_error: None,
            path: Default::default(),
        };
        assert!(collection.configuration_interface());
        collection.reports.as_mut().unwrap().feature = report(6, Some(5));
        assert!(!collection.configuration_interface());
        collection.connection = Connection::Receiver;
        collection.usage_page = 0xff02;
        collection.usage = 2;
        collection.reports = Some(Reports {
            input: report(20, Some(0x13)),
            output: report(20, Some(0x13)),
            feature: report(0, None),
        });
        assert!(collection.configuration_interface());
        collection.usage_page = 0xff04;
        assert!(!collection.configuration_interface());
        assert!(connection(0x3554, 0xfa08).is_none());
    }
}
