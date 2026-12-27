const DEFAULT_WIDTH: usize = 100;

#[derive(Clone, Copy)]
pub enum Stream {
    Out,
    Err,
}

#[cfg(windows)]
mod system {
    use super::Stream;
    use std::ffi::c_void;

    const VIRTUAL_TERMINAL: u32 = 4;

    #[repr(C)]
    #[derive(Default)]
    struct Info {
        size: [i16; 2],
        cursor: [i16; 2],
        attributes: u16,
        window: [i16; 4],
        largest: [i16; 2],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(id: u32) -> *mut c_void;
        fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut c_void, mode: u32) -> i32;
        fn GetConsoleScreenBufferInfo(handle: *mut c_void, info: *mut Info) -> i32;
    }

    fn handle(stream: Stream) -> *mut c_void {
        let id = match stream {
            Stream::Out => -11i32,
            Stream::Err => -12i32,
        };
        // SAFETY: takes no pointers
        unsafe { GetStdHandle(id as u32) }
    }

    pub fn enable_colour(stream: Stream) -> bool {
        let (h, mut mode) = (handle(stream), 0);
        // SAFETY: mode outlives the call, bad handles return 0
        unsafe { GetConsoleMode(h, &mut mode) == 0 || SetConsoleMode(h, mode | VIRTUAL_TERMINAL) != 0 }
    }

    pub fn width(stream: Stream) -> Option<usize> {
        let mut info = Info::default();
        // SAFETY: info outlives the call and has the layout of CONSOLE_SCREEN_BUFFER_INFO
        let ok = unsafe { GetConsoleScreenBufferInfo(handle(stream), &mut info) } != 0;
        ok.then(|| (info.window[2] - info.window[0] + 1).max(0) as usize)
    }
}

#[cfg(unix)]
mod system {
    use super::Stream;
    use std::ffi::{c_int, c_ulong};

    const WINDOW_SIZE: c_ulong = if cfg!(target_os = "linux") { 0x5413 } else { 0x4008_7468 };

    extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }

    pub fn enable_colour(_: Stream) -> bool {
        true
    }

    pub fn width(stream: Stream) -> Option<usize> {
        let fd = match stream {
            Stream::Out => 1,
            Stream::Err => 2,
        };
        let mut size = [0u16; 4];
        // SAFETY: size outlives the call and has the layout of winsize
        (unsafe { ioctl(fd, WINDOW_SIZE, size.as_mut_ptr()) } == 0).then_some(size[1] as usize)
    }
}

pub fn enable_colour(stream: Stream) -> bool {
    system::enable_colour(stream)
}

pub fn width(stream: Stream) -> usize {
    let set = || std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok());
    system::width(stream).filter(|&w| w > 0).or_else(set).unwrap_or(DEFAULT_WIDTH).clamp(40, 400)
}
