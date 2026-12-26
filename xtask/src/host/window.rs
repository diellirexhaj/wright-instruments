//! Opens the window of the plugin inside one of the test host, clicks on it and takes a
//! picture. No sound device is involved.

use super::{Instance, Note, ensure, material, ok};
use crate::Result;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComWrapper};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Storage::Xps::PrintWindow;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const RATE: f64 = 48_000.0;
const BLOCK: usize = 480;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

unsafe extern "system" fn procedure(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// The window around the plugin's one.
struct Parent(HWND);

impl Parent {
    fn new() -> Result<Self> {
        let name = wide("wright-check");
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let mut class: WNDCLASSW = std::mem::zeroed();
            class.lpfnWndProc = Some(procedure);
            class.hInstance = GetModuleHandleW(null());
            class.lpszClassName = name.as_ptr();
            RegisterClassW(&class);
            // Somebody may be working or sleeping here: with WRIGHT_ASIDE the windows open outside of the screen.
            let aside = std::env::var_os("WRIGHT_ASIDE").is_some();
            let (style, left) = if aside { (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, -9000) } else { (WS_EX_NOACTIVATE, 40) };
            let window = CreateWindowExW(
                style,
                name.as_ptr(),
                wide("Wright check").as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                left,
                40,
                400,
                300,
                null_mut(),
                null_mut(),
                class.hInstance,
                null(),
            );
            ensure("no parent window", !window.is_null())?;
            Ok(Self(window))
        }
    }

    /// Gives the inside of the window this size.
    fn resize(&self, width: i32, height: i32) {
        unsafe {
            let mut outer = RECT { left: 0, top: 0, right: width, bottom: height };
            AdjustWindowRect(&mut outer, WS_OVERLAPPEDWINDOW, 0);
            let flags = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
            let (width, height) = (outer.right - outer.left, outer.bottom - outer.top);
            SetWindowPos(self.0, null_mut(), 0, 0, width, height, flags);
        }
    }

    fn child(&self) -> HWND {
        unsafe { GetWindow(self.0, GW_CHILD) }
    }
}

impl Drop for Parent {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

/// Lets the plugin choose the size of its window.
struct PlugFrame {
    parent: HWND,
    requests: Cell<u32>,
}

impl Class for PlugFrame {
    type Interfaces = (IPlugFrame,);
}

impl IPlugFrameTrait for PlugFrame {
    unsafe fn resizeView(&self, view: *mut IPlugView, size: *mut ViewRect) -> tresult {
        self.requests.set(self.requests.get() + 1);
        let (width, height) = unsafe { ((*size).right - (*size).left, (*size).bottom - (*size).top) };
        // Not dropped, because it is only borrowed.
        let parent = std::mem::ManuallyDrop::new(Parent(self.parent));
        parent.resize(width, height);
        match unsafe { vst3::ComRef::from_raw(view) } {
            Some(view) => unsafe { view.onSize(size) },
            None => kInvalidArgument,
        }
    }
}

struct Desk<'a> {
    plugin: &'a Instance,
    parent: Parent,
    view: ComPtr<IPlugView>,
    signal: Vec<f32>,
    notes: Vec<Note>,
    played: Cell<usize>,
    /// Milliseconds until the window was there.
    opened: Cell<u128>,
    /// What the window has told the host.
    seen: RefCell<Vec<(ParamID, ParamValue)>>,
}

impl Desk<'_> {
    /// Lets time pass, with music playing.
    fn wait(&self, time: Duration) -> Result<()> {
        let end = Instant::now() + time;
        let mut messages = 0;
        while Instant::now() < end {
            unsafe {
                let mut message: MSG = std::mem::zeroed();
                while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    // The real pointer is somewhere else, so Windows reports after every move that
                    // it has left the window. For the one that is played here that is not true.
                    if message.message == MOUSE_LEFT {
                        continue;
                    }
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                    // A window that asks to be painted without end would block the host.
                    messages += 1;
                    ensure(format!("the window does not rest, last message {:#x}", message.message), messages < 20_000)?;
                }
            }
            let start = self.played.get() % (self.signal.len() - BLOCK);
            self.played.set(start + BLOCK);
            let notes: Vec<Note> =
                self.notes.iter().filter(|n| (start..start + BLOCK).contains(&n.0)).map(|n| Note(n.0 - start, n.1, n.2)).collect();
            let changes = self.plugin.handler.edits.borrow_mut().split_off(0);
            self.plugin.play(&self.signal[start..start + BLOCK], &notes, BLOCK, &changes)?;
            self.seen.borrow_mut().extend(changes);
            std::thread::sleep(Duration::from_millis(8));
        }
        Ok(())
    }

    fn open(&self) -> Result<()> {
        let (width, height) = self.size()?;
        self.parent.resize(width, height);
        let parent = self.parent.0.cast::<c_void>();
        let started = Instant::now();
        ok("attached", unsafe { self.view.attached(parent, kPlatformTypeHWND) })?;
        self.opened.set(started.elapsed().as_millis());
        unsafe { ShowWindow(self.parent.0, SW_SHOWNOACTIVATE) };
        // Hosts ask for the size again, because only now the screen is known.
        let (width, height) = self.size()?;
        self.parent.resize(width, height);
        Ok(())
    }

    fn close(&self) -> Result<()> {
        ok("removed", unsafe { self.view.removed() })?;
        unsafe { ShowWindow(self.parent.0, SW_HIDE) };
        Ok(())
    }

    /// The host drags the corner of the window.
    fn drag(&self, width: i32, height: i32) -> Result<()> {
        let mut r = ViewRect { left: 0, top: 0, right: width, bottom: height };
        unsafe {
            ok("canResize", self.view.canResize())?;
            ok("checkSizeConstraint", self.view.checkSizeConstraint(&mut r))?;
        }
        ensure(
            format!("{width} x {height} became {} x {}", r.right, r.bottom),
            (r.right - width).abs() < 3 && (r.bottom - height).abs() < 3,
        )?;
        self.parent.resize(r.right, r.bottom);
        ok("onSize", unsafe { self.view.onSize(&mut r) })?;
        self.wait(Duration::from_millis(600))?;
        ensure(format!("the window went on to {:?}", self.size()?), self.size()? == (r.right, r.bottom))
    }

    /// Pixels for one logical unit on this screen.
    fn dpi(&self) -> f32 {
        unsafe { GetDpiForWindow(self.parent.0) as f32 / 96.0 }
    }

    fn size(&self) -> Result<(i32, i32)> {
        let mut r = ViewRect { left: 0, top: 0, right: 0, bottom: 0 };
        ok("getSize", unsafe { self.view.getSize(&mut r) })?;
        Ok((r.right - r.left, r.bottom - r.top))
    }

    /// A click at a place given in parts of the width and height.
    fn click(&self, x: f32, y: f32) -> Result<()> {
        let child = self.parent.child();
        let (width, height) = self.size()?;
        let (x, y) = ((x * width as f32) as isize, (y * height as f32) as isize);
        let at = y << 16 | x;
        for (message, keys) in [(WM_MOUSEMOVE, 0), (WM_LBUTTONDOWN, 1), (WM_LBUTTONUP, 0)] {
            unsafe { PostMessageW(child, message, keys as usize, at) };
            self.wait(Duration::from_millis(80))?;
        }
        Ok(())
    }

    fn picture(&self, file: &Path) -> Result<()> {
        let (width, height) = self.size()?;
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        unsafe {
            let screen = GetDC(null_mut());
            let memory = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, width, height);
            let old = SelectObject(memory, bitmap);
            // PW_CLIENTONLY and PW_RENDERFULLCONTENT, which OpenGL needs.
            PrintWindow(self.parent.0, memory, 3);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let to = pixels.as_mut_ptr().cast::<c_void>();
            GetDIBits(memory, bitmap, 0, height as u32, to, &mut info, DIB_RGB_COLORS);
            SelectObject(memory, old);
            DeleteObject(bitmap);
            DeleteDC(memory);
            ReleaseDC(null_mut(), screen);
        }
        let rgb: Vec<u8> = pixels.as_chunks::<4>().0.iter().flat_map(|[b, g, r, _]| [*r, *g, *b]).collect();
        let bright = rgb.iter().filter(|c| **c > 60).count();
        image::save_buffer(file, &rgb, width as u32, height as u32, image::ColorType::Rgb8)?;
        // Some themes are nearly black, but none is empty.
        ensure("the window is empty", bright > rgb.len() / 200)
    }
}

/// `WM_MOUSELEAVE`
const MOUSE_LEFT: u32 = 0x02a3;

/// Runs through what a player does with the window: opens it, turns the volume knob, changes the
/// size, closes it and opens it again.
pub(super) fn check(plugin: &Instance, file: &Path) -> Result<String> {
    plugin.start(RATE, BLOCK, false)?;
    let (signal, notes) = material(RATE, 2.0);
    let view = unsafe { ComPtr::from_raw(plugin.controller.createView(ViewType::kEditor)) };
    let desk = Desk {
        plugin,
        parent: Parent::new()?,
        view: view.ok_or("there is no window")?,
        signal,
        notes,
        played: Cell::new(0),
        opened: Cell::new(0),
        seen: RefCell::default(),
    };
    let frame = ComWrapper::new(PlugFrame { parent: desk.parent.0, requests: Cell::new(0) });
    let as_frame = frame.to_com_ptr::<IPlugFrame>().ok_or("no frame")?;
    unsafe {
        ok("isPlatformTypeSupported", desk.view.isPlatformTypeSupported(kPlatformTypeHWND))?;
        ok("setFrame", desk.view.setFrame(as_frame.as_ptr()))?;
    }
    desk.open()?;
    let opened = desk.opened.get();
    desk.wait(Duration::from_millis(1100))?;
    let (w, h) = desk.size()?;
    desk.picture(file)?;
    ensure(format!("the window changes parameters by itself: {:?}", desk.seen.borrow()), desk.seen.borrow().is_empty())?;

    // The switch at the top right turns the plugin off and on again.
    let bypass = plugin.param("Bypass")?;
    let scale = 1.0 / w as f32;
    let natural = w as f32 / desk.dpi();
    for on in [1.0, 0.0] {
        desk.click(1.0 - 30.0 / natural, 26.0 * desk.dpi() * (w as f32 / h as f32) * scale)?;
        desk.wait(Duration::from_millis(150))?;
        let seen = desk.seen.take();
        if seen.is_empty() {
            // Shows whether the click arrived and only the host was not told.
            desk.picture(&file.with_extension("click.png"))?;
        }
        ensure(format!("a click on the switch gave {seen:?}"), seen.iter().any(|s| s.0 == bypass && s.1 == on))?;
    }

    let part = |t: f32| ((w as f32 * t).round() as i32, (h as f32 * t).round() as i32);
    let small = part(0.75);
    desk.drag(small.0, small.1)?;
    desk.close()?;
    desk.wait(Duration::from_millis(100))?;
    desk.open()?;
    desk.wait(Duration::from_millis(250))?;
    let now = desk.size()?;
    ensure(format!("the size {small:?} was forgotten, it is {now:?}"), (now.0 - small.0).abs() < 3 && (now.1 - small.1).abs() < 3)?;
    desk.close()?;
    unsafe { desk.view.setFrame(null_mut()) };
    Ok(format!("{w} x {h}, open after {opened} ms"))
}
