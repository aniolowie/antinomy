// Win32/D3D11 host adapted from Tacita's overlay_d3d11 example (see LICENSE).
#[cfg(not(windows))]
fn main() {
    eprintln!("This Tacita menu requires Windows and Direct3D 11.");
    std::process::exit(1);
}

#[cfg(windows)]
mod menu;

#[cfg(windows)]
mod win32 {
    use std::{cell::RefCell, error::Error, path::PathBuf, time::Instant};

    use tacita::context::Context;
    use tacita_d3d11::D3d11Backend;
    use tacita_win32::Win32InputAdapter;
    use windows::core::{w, Interface};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
    use windows::Win32::Graphics::Dxgi::Common::{
        DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_MODE_DESC, DXGI_SAMPLE_DESC,
    };
    use windows::Win32::Graphics::Dxgi::{
        IDXGIDevice, IDXGIFactory, DXGI_PRESENT, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_DISCARD,
        DXGI_USAGE_RENDER_TARGET_OUTPUT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, LoadCursorW,
        PeekMessageW, PostQuitMessage, RegisterClassW, ShowWindow, TranslateMessage, CW_USEDEFAULT,
        IDC_ARROW, MSG, PM_REMOVE, SW_SHOW, WM_CAPTURECHANGED, WM_DESTROY, WM_KILLFOCUS,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_QUIT, WM_SIZE, WNDCLASSW, WS_CAPTION,
        WS_SYSMENU,
    };

    use crate::menu::Menu;

    thread_local! {
        static INPUT: RefCell<Win32InputAdapter> = RefCell::new(Win32InputAdapter::new());
    }

    unsafe extern "system" fn wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_DESTROY {
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }

        INPUT.with_borrow_mut(|input| match msg {
            WM_KILLFOCUS | WM_CAPTURECHANGED => input.clear_held(),
            WM_LBUTTONDOWN | WM_LBUTTONUP => {
                // The adapter reads the cursor position from move messages only.
                input.handle_message(WM_MOUSEMOVE, wparam.0, lparam.0);
                input.handle_message(msg, wparam.0, lparam.0);
            }
            _ => {
                input.handle_message(msg, wparam.0, lparam.0);
            }
        });

        match msg {
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(hwnd) };
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let _ = unsafe { ReleaseCapture() };
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    pub fn run() -> Result<(), Box<dyn Error>> {
        let font_path = PathBuf::from(std::env::var_os("WINDIR").ok_or("WINDIR is not set")?)
            .join("Fonts")
            .join("segoeui.ttf");
        let font = std::fs::read(&font_path)
            .map_err(|err| format!("could not read {}: {err}", font_path.display()))?;
        let mut gui = Context::new(&font).map_err(|err| format!("font load failed: {err}"))?;
        let (mut backend, device, device_context) = D3d11Backend::create_device()?;

        let instance = HINSTANCE::from(unsafe { GetModuleHandleW(None) }?);
        let class_name = w!("LabTacitaMenu");
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }?,
            lpszClassName: class_name,
            ..Default::default()
        };
        if unsafe { RegisterClassW(&class) } == 0 {
            return Err(windows::core::Error::from_win32().into());
        }
        let hwnd = unsafe {
            CreateWindowExW(
                Default::default(),
                class_name,
                w!("Lab settings"),
                WS_CAPTION | WS_SYSMENU,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                640,
                420,
                None,
                None,
                Some(instance),
                None,
            )?
        };
        let mut client = RECT::default();
        unsafe { GetClientRect(hwnd, &mut client) }?;
        let width = client.right - client.left;
        let height = client.bottom - client.top;
        let viewport = [width as f32, height as f32];
        INPUT.with_borrow_mut(|input| {
            input.handle_message(WM_SIZE, 0, ((height as isize) << 16) | width as isize);
        });

        let desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC {
                Width: width as u32,
                Height: height as u32,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                ..Default::default()
            },
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            OutputWindow: hwnd,
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
            ..Default::default()
        };
        let dxgi_device: IDXGIDevice = device.cast()?;
        let factory: IDXGIFactory = unsafe { dxgi_device.GetAdapter()?.GetParent() }?;
        let mut swap_chain = None;
        unsafe { factory.CreateSwapChain(&device, &desc, &mut swap_chain) }.ok()?;
        let swap_chain = swap_chain.ok_or("DXGI returned no swap chain")?;
        let buffer: ID3D11Texture2D = unsafe { swap_chain.GetBuffer(0) }?;
        let mut target = None;
        unsafe { device.CreateRenderTargetView(&buffer, None, Some(&mut target)) }?;
        let target = target.ok_or("D3D11 returned no render target")?;

        let _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
        let mut menu = Menu::default();
        let mut uploaded_atlas = None;
        let mut last_frame = Instant::now();
        let mut message = MSG::default();
        loop {
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                if message.message == WM_QUIT {
                    return Ok(());
                }
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                // Give Tacita a frame for each left-button edge, even if both are queued.
                if matches!(message.message, WM_LBUTTONDOWN | WM_LBUTTONUP) {
                    break;
                }
            }

            let now = Instant::now();
            let dt = (now - last_frame).as_secs_f32().clamp(0.0001, 0.25);
            last_frame = now;
            INPUT.with_borrow_mut(|input| {
                let frame = input.begin_frame();
                gui.set_input(frame.input_state());
                input.end_frame(frame);
            });
            gui.new_frame(dt);
            menu.draw(&mut gui);

            let generation = gui.font().atlas_generation();
            if uploaded_atlas != Some(generation) {
                let (pixels, width, height) = gui.font().atlas_pixels();
                backend.upload_atlas(pixels, width, height)?;
                uploaded_atlas = Some(generation);
            }

            let draw = gui.render();
            unsafe { device_context.ClearRenderTargetView(&target, &menu.background()) };
            backend.render(&draw, &target, viewport)?;
            unsafe { swap_chain.Present(1, DXGI_PRESENT(0)) }.ok()?;
        }
    }
}

#[cfg(windows)]
fn main() {
    if let Err(err) = win32::run() {
        eprintln!("Could not run the Tacita menu: {err}");
        std::process::exit(1);
    }
}
