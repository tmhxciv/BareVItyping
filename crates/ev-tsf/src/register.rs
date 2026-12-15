//! Đăng ký / gỡ đăng ký: khóa COM InprocServer32, profile bàn phím tiếng Việt và các category TSF.

use crate::globals::{instance, CLSID_TEXT_SERVICE, LANGID_VIETNAMESE, PROFILES};
use windows::core::{Result, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, MAX_PATH};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE,
    KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, ITfCategoryMgr,
    ITfInputProcessorProfileMgr, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, GUID_TFCAT_TIPCAP_UIELEMENTENABLED, GUID_TFCAT_TIP_KEYBOARD,
};

const CATEGORIES: [GUID; 4] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
];

fn clsid_key() -> String {
    format!("SOFTWARE\\Classes\\CLSID\\{{{:?}}}", CLSID_TEXT_SERVICE)
}

fn tip_key() -> String {
    format!(
        "SOFTWARE\\Microsoft\\CTF\\TIP\\{{{:?}}}",
        CLSID_TEXT_SERVICE
    )
}

fn delete_tree(path: String) -> Result<()> {
    let err = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, &HSTRING::from(path)) };
    if err != ERROR_SUCCESS && err != ERROR_FILE_NOT_FOUND {
        return err.ok();
    }
    Ok(())
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn dll_path() -> Vec<u16> {
    let mut buf = vec![0u16; MAX_PATH as usize * 4];
    let n = unsafe { GetModuleFileNameW(Some(instance().into()), &mut buf) } as usize;
    buf.truncate(n);
    buf
}

fn set_string(key: HKEY, name: Option<&str>, value: &[u16]) -> Result<()> {
    let mut data: Vec<u16> = value.to_vec();
    data.push(0);
    let bytes = unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2) };
    let name = name.map(HSTRING::from);
    let name_ptr = name.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr()));
    unsafe { RegSetValueExW(key, name_ptr, None, REG_SZ, Some(bytes)) }.ok()
}

fn register_com() -> Result<()> {
    let path = HSTRING::from(format!("{}\\InprocServer32", clsid_key()));
    let mut key = HKEY::default();
    unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            &path,
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
        .ok()?;
    }
    let result = set_string(key, None, &dll_path())
        .and_then(|_| set_string(key, Some("ThreadingModel"), &wide("Apartment")));
    unsafe {
        let _ = RegCloseKey(key);
    }
    result
}

pub fn register() -> Result<()> {
    register_com()?;
    unsafe {
        let profiles: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let icon = dll_path();
        for (guid, name, _) in PROFILES {
            profiles.RegisterProfile(
                &CLSID_TEXT_SERVICE,
                LANGID_VIETNAMESE,
                &guid,
                &wide(name),
                &icon,
                0,
                HKL::default(),
                0,
                true,
                0,
            )?;
        }
        let categories: ITfCategoryMgr =
            CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
        for cat in CATEGORIES {
            categories.RegisterCategory(&CLSID_TEXT_SERVICE, &cat, &CLSID_TEXT_SERVICE)?;
        }
    }
    Ok(())
}

pub fn unregister() -> Result<()> {
    unsafe {
        if let Ok(categories) =
            CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
        {
            for cat in CATEGORIES {
                let _ =
                    categories.UnregisterCategory(&CLSID_TEXT_SERVICE, &cat, &CLSID_TEXT_SERVICE);
            }
        }
        if let Ok(profiles) = CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        ) {
            for (guid, _, _) in PROFILES {
                let _ =
                    profiles.UnregisterProfile(&CLSID_TEXT_SERVICE, LANGID_VIETNAMESE, &guid, 0);
            }
        }
    }
    // TSF leaves the emptied TIP key behind; remove it so nothing of ours stays registered.
    delete_tree(tip_key())?;
    delete_tree(clsid_key())
}
