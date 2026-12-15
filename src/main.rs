use windows::Win32::Foundation::HWND;

mod bindings;

fn main() {
    println!("Hello, world!");
    let hwnd= HWND::default();
    unsafe {
        bindings::Bar(hwnd);
    }
}
