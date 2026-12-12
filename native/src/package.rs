//! Behaviour that differs when 3ibada runs from its MSIX package (Microsoft Store or
//! sideloaded). The same exe runs both ways; nothing here applies to the portable exe.
use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, StartupTask};
use windows::core::HSTRING;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

/// Matches `TaskId` in `packaging/msix/AppxManifest.xml`.
const STARTUP_TASK: &str = "IbadaStartup";

pub fn is_packaged() -> bool {
    let mut len = 0u32;
    // APPMODEL_ERROR_NO_PACKAGE (15700) means a plain, unpackaged process.
    unsafe { GetCurrentPackageFullName(&mut len, None).0 != 15700 }
}

/// True when Windows started us at sign-in through the package's startup task.
pub fn launched_by_startup_task() -> bool {
    if !is_packaged() { return false; }
    AppInstance::GetActivatedEventArgs().ok().and_then(|a| a.Kind().ok()) == Some(ActivationKind::StartupTask)
}

/// Packaged apps cannot use the Run registry key (their HKCU writes are virtualised),
/// so autostart goes through the declared StartupTask. Runs on a worker thread
/// because the WinRT calls block.
pub fn set_startup_task(on: bool) {
    std::thread::spawn(move || {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let Ok(op) = StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK)) else { return };
        let Ok(task) = op.join() else { return };
        if on {
            if let Ok(op) = task.RequestEnableAsync() { let _ = op.join(); }
        } else {
            let _ = task.Disable();
        }
    });
}
