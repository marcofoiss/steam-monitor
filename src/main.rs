#![windows_subsystem = "windows"]

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::process::Command;
use std::thread;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_TERMINATE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
};

struct EnumData {
    pids: Vec<u32>,
    visible: bool,
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let data = &mut *(lparam as *mut EnumData);
    if IsWindowVisible(hwnd) != 0 {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if data.pids.contains(&pid) {
            data.visible = true;
            return 0;
        }
    }
    1
}

fn get_pids_by_name(target: &str) -> Vec<u32> {
    let mut pids = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == -1isize as _ {
            return pids;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                let name = OsString::from_wide(&entry.szExeFile[..len]);
                if name.to_string_lossy().eq_ignore_ascii_case(target) {
                    pids.push(entry.th32ProcessID);
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    pids
}

fn get_process_path(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(handle);
        if ok != 0 {
            Some(String::from_utf16_lossy(&buf[..size as usize]))
        } else {
            None
        }
    }
}

fn kill_processes(target: &str) {
    for pid in get_pids_by_name(target) {
        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if !handle.is_null() {
                TerminateProcess(handle, 1);
                CloseHandle(handle);
            }
        }
    }
}

fn main() {
    let mut era_aperto = false;

    loop {
        thread::sleep(Duration::from_secs(2));
        let helper_pids = get_pids_by_name("steamwebhelper.exe");

        let mut aperto = false;
        if !helper_pids.is_empty() {
            let mut data = EnumData {
                pids: helper_pids,
                visible: false,
            };
            unsafe {
                EnumWindows(Some(enum_windows_cb), &mut data as *mut _ as LPARAM);
            }
            aperto = data.visible;
        }

        if aperto {
            era_aperto = true;
        } else if era_aperto {
            if let Some(&steam_pid) = get_pids_by_name("steam.exe").first() {
                if let Some(path) = get_process_path(steam_pid) {
                    let _ = Command::new(path).arg("-shutdown").spawn();
                }
            }
            thread::sleep(Duration::from_secs(3));
            kill_processes("steam.exe");
            kill_processes("steamwebhelper.exe");
            kill_processes("LuaTools.exe");
            era_aperto = false;
        }
    }
}
