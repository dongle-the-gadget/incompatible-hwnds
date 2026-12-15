windows_core::link!("foo.dll" "system" fn Bar(hwnd : HWND) -> windows_core::HRESULT);
pub type HWND = *mut HWND__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HWND__ {
    pub unused: i32,
}
