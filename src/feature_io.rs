use std::{
    ffi::CStr,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr, thread,
    time::Duration,
};

use anyhow::{Context, Result};
use windows_sys::Win32::{
    Foundation::{
        ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE, WAIT_TIMEOUT,
    },
    Storage::FileSystem::{
        CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    },
    System::{
        IO::{CancelIoEx, DeviceIoControl, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED},
        Threading::CreateEventW,
    },
};

use crate::protocol::{FeatureTransport, REPORT_BYTES, SettingsWrite};

// HID_IN_CTL_CODE(100) and HID_OUT_CTL_CODE(100).
const SET_FEATURE: u32 = 0x000b_0191;
const GET_FEATURE: u32 = 0x000b_0192;
const REQUEST_TIMEOUT_MS: u32 = 1000;

pub(crate) struct WiredIo(OwnedHandle);

impl WiredIo {
    pub(crate) fn open(path: &CStr) -> Result<Self> {
        let path: Vec<_> = path.to_str()?.encode_utf16().chain([0]).collect();
        let handle = unsafe {
            CreateFileW(
                path.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error())
                .context("Opening the wired configuration interface");
        }
        Ok(Self(unsafe { OwnedHandle::from_raw_handle(handle) }))
    }

    fn transfer(&self, code: u32, report: &mut [u8; REPORT_BYTES]) -> io::Result<usize> {
        let event = unsafe { CreateEventW(ptr::null(), 1, 0, ptr::null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        let event = unsafe { OwnedHandle::from_raw_handle(event) };
        let mut operation = OVERLAPPED {
            hEvent: event.as_raw_handle(),
            ..Default::default()
        };
        let handle = self.0.as_raw_handle();
        let buffer = report.as_mut_ptr().cast();
        let length = REPORT_BYTES as u32;
        let (output, capacity) = if code == GET_FEATURE {
            (buffer, length)
        } else {
            (ptr::null_mut(), 0)
        };
        let mut transferred = 0;
        // The report, event and operation stay alive until the driver completes this request,
        // including when cancellation races with a successful transfer.
        let immediate = unsafe {
            DeviceIoControl(
                handle,
                code,
                buffer,
                length,
                output,
                capacity,
                &mut transferred,
                &mut operation,
            )
        };
        if immediate != 0 {
            return Ok(transferred as usize);
        }
        let start_error = io::Error::last_os_error();
        if start_error.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
            return Err(start_error);
        }
        let done = unsafe {
            GetOverlappedResultEx(handle, &operation, &mut transferred, REQUEST_TIMEOUT_MS, 0)
        };
        if done != 0 {
            return Ok(transferred as usize);
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(WAIT_TIMEOUT as i32) {
            unsafe {
                CancelIoEx(handle, &operation);
                GetOverlappedResult(handle, &operation, &mut transferred, 1);
            }
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Wired HID request exceeded one second",
            ));
        }
        Err(error)
    }

    pub(crate) fn write_settings(&mut self, packet: &SettingsWrite) -> Result<()> {
        thread::sleep(Duration::from_millis(60));
        let mut report = *packet.bytes();
        let result = self.transfer(SET_FEATURE, &mut report);
        thread::sleep(Duration::from_millis(100));
        result.context("Sending wired settings report")?;
        Ok(())
    }
}

impl FeatureTransport for WiredIo {
    fn exchange(
        &mut self,
        request: &[u8; REPORT_BYTES],
        reply: &mut [u8; REPORT_BYTES],
    ) -> Result<usize> {
        thread::sleep(Duration::from_millis(20));
        let mut selector = *request;
        self.transfer(SET_FEATURE, &mut selector)
            .context("Sending wired read selector")?;
        thread::sleep(Duration::from_millis(20));
        reply[0] = request[0];
        self.transfer(GET_FEATURE, reply)
            .context("Reading wired feature report")
    }
}
