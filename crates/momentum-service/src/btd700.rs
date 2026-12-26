//! Clé USB BTD 700 branchée au PC (Windows) : lecture de son état par le
//! rapport HID du fabricant. Questions et décodage : `momentum_core::btd700`,
//! qui ne connaît que des lectures.

use std::time::{Duration, Instant};

use momentum_core::btd700::{PRODUCT_ID, Query, REPORT_SIZE, Status, USAGE_PAGE, VENDOR_ID};
use momentum_core::i18n::tr;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
    CM_Get_Device_Interface_ListW, CR_SUCCESS,
};
use windows::Win32::Devices::HumanInterfaceDevice::{
    HIDP_CAPS, HidD_FreePreparsedData, HidD_GetHidGuid, HidD_GetPreparsedData, HidP_GetCaps,
    PHIDP_PREPARSED_DATA,
};
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile,
    WriteFile,
};
use windows::Win32::System::IO::{
    CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED,
};
use windows::Win32::System::Threading::CreateEventW;
use windows::core::{HSTRING, PCWSTR};

/// Temps laissé à la clé pour chaque question.
const ANSWER: Duration = Duration::from_millis(500);

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: poignée ouverte par ce module, fermée une seule fois.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// État de la clé ; `Ok(None)` si aucune n'est branchée. Bloquant (moins de
/// trois secondes) : hors du fil de l'interface.
pub fn read() -> Result<Option<Status>, String> {
    let Some(device) = open() else {
        return Ok(None);
    };
    let mut status = Status::default();
    for query in Query::ALL {
        if let Some(answer) = ask(&device, query).map_err(|e| e.message())? {
            status.store(query, &answer);
        }
    }
    if status == Status::default() {
        return Err(tr("la clé ne répond pas").to_string());
    }
    Ok(Some(status))
}

/// Interface de commande de la clé : bon fabricant, bon produit et page
/// d'usage du rapport de commande (la clé expose aussi des touches).
fn open() -> Option<Handle> {
    let wanted = format!("vid_{VENDOR_ID:04x}&pid_{PRODUCT_ID:04x}");
    interfaces()
        .into_iter()
        .filter(|path| path.to_lowercase().contains(&wanted))
        .find_map(|path| {
            // SAFETY: chemin vivant pendant l'appel ; poignée rendue à `Handle`.
            let device = Handle(
                unsafe {
                    CreateFileW(
                        &HSTRING::from(path),
                        (GENERIC_READ | GENERIC_WRITE).0,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        None,
                        OPEN_EXISTING,
                        FILE_FLAG_OVERLAPPED,
                        None,
                    )
                }
                .ok()?,
            );
            is_command_interface(&device).then_some(device)
        })
}

/// Chemins des interfaces HID présentes.
fn interfaces() -> Vec<String> {
    // SAFETY: tampon dimensionné par Windows, vivant pendant les appels.
    unsafe {
        let class = HidD_GetHidGuid();
        let mut length = 0;
        let flags = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
        if CM_Get_Device_Interface_List_SizeW(&mut length, &class, PCWSTR::null(), flags)
            != CR_SUCCESS
        {
            return Vec::new();
        }
        let mut list = vec![0u16; length as usize];
        if CM_Get_Device_Interface_ListW(&class, PCWSTR::null(), &mut list, flags) != CR_SUCCESS {
            return Vec::new();
        }
        list.split(|c| *c == 0)
            .filter(|path| !path.is_empty())
            .map(String::from_utf16_lossy)
            .collect()
    }
}

fn is_command_interface(device: &Handle) -> bool {
    let mut data = PHIDP_PREPARSED_DATA::default();
    let mut caps = HIDP_CAPS::default();
    // SAFETY: poignée ouverte ; données rendues à Windows après lecture.
    unsafe {
        if HidD_GetPreparsedData(device.0, &mut data) == 0 {
            return false;
        }
        let read = HidP_GetCaps(data, &mut caps).is_ok();
        HidD_FreePreparsedData(data);
        read && caps.UsagePage == USAGE_PAGE
            && usize::from(caps.OutputReportByteLength) == REPORT_SIZE
            && usize::from(caps.InputReportByteLength) == REPORT_SIZE
    }
}

fn ask(device: &Handle, query: Query) -> windows::core::Result<Option<Vec<u8>>> {
    let mut report = query.report();
    transfer(device, Transfer::Write(&mut report), ANSWER)?;
    let deadline = Instant::now() + ANSWER;
    // La clé peut glisser un message d'elle-même avant la réponse.
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let mut buffer = [0; REPORT_SIZE];
        let Some(read) = transfer(device, Transfer::Read(&mut buffer), left)? else {
            break;
        };
        if let Some(answer) = query.answer(&buffer[..read]) {
            return Ok(Some(answer.to_vec()));
        }
    }
    Ok(None)
}

enum Transfer<'a> {
    Read(&'a mut [u8]),
    Write(&'a mut [u8]),
}

/// Lecture ou écriture d'un rapport, annulée après `limit` (`None`).
fn transfer(
    device: &Handle,
    what: Transfer,
    limit: Duration,
) -> windows::core::Result<Option<usize>> {
    // SAFETY: le tampon et `overlapped` vivent jusqu'à la fin de l'opération :
    // elle est terminée, ou annulée puis attendue, avant de sortir.
    unsafe {
        let event = Handle(CreateEventW(None, true, false, None)?);
        let mut overlapped = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        let started = match what {
            Transfer::Read(buffer) => ReadFile(device.0, Some(buffer), None, Some(&mut overlapped)),
            Transfer::Write(buffer) => {
                WriteFile(device.0, Some(buffer), None, Some(&mut overlapped))
            }
        };
        if let Err(e) = started
            && e.code() != windows::Win32::Foundation::ERROR_IO_PENDING.to_hresult()
        {
            return Err(e);
        }
        let mut done = 0;
        let wait = u32::try_from(limit.as_millis()).unwrap_or(u32::MAX).max(1);
        if GetOverlappedResultEx(device.0, &overlapped, &mut done, wait, false).is_ok() {
            return Ok(Some(done as usize));
        }
        let _ = CancelIoEx(device.0, Some(&overlapped));
        Ok(GetOverlappedResult(device.0, &overlapped, &mut done, true)
            .is_ok()
            .then_some(done as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_key_is_not_an_error() {
        // Sans clé (CI), ou avec elle : jamais d'erreur de recherche.
        assert!(interfaces().iter().all(|p| p.starts_with(r"\\?\")));
    }

    /// Lecture réelle : `cargo test -p momentum-service -- --ignored btd700 --nocapture`.
    #[test]
    #[ignore = "clé BTD 700"]
    fn the_btd700_answers() {
        println!("clé BTD 700 : {:?}", read().map(|s| s.map(|s| s.lines())));
    }
}
