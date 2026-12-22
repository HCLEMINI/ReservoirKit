//! Win32 小工具：进程私有内存（PagefileUsage，任务管理器同口径）与单实例互斥锁。

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, SetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{CreateMutexW, GetCurrentProcess};

/// windui 单实例 app_id（同时用于 `claim_instance` 与 `App::single_instance`，必须一致）。
pub const APP_ID: &str = "DD.ReservoirKit";

/// GUI 全局命名互斥锁（`Local\` = 当前登录会话内唯一）。
const GLOBAL_MUTEX: &str = "Local\\DD.ReservoirKit.Resident";

/// 进程私有提交内存（MB），与任务管理器「内存」/ GetProcessMemoryInfo 的 PagefileUsage 一致。
pub fn private_mb() -> f32 {
    unsafe {
        let mut pmc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        pmc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
            pmc.PagefileUsage as f32 / (1024.0 * 1024.0)
        } else {
            0.0
        }
    }
}

/// 尝试成为当前会话唯一实例。返回 `true` = 已持锁；`false` = 已有实例在运行。
/// 成功时句柄故意不关闭，随进程退出由系统释放。
pub fn acquire_instance() -> bool {
    let name: Vec<u16> = GLOBAL_MUTEX
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        SetLastError(0);
        let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if h.is_null() {
            return true;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(h);
            false
        } else {
            true
        }
    }
}