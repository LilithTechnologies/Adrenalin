use crate::session::Session;
use anyhow::Result;
use std::cell::RefCell;

#[derive(Default)]
struct Shared {
    session: Session,
    input: [Vec<u8>; 2],
    output: Vec<u8>,
}

thread_local! {
    static SHARED: RefCell<Shared> = RefCell::default();
}

fn call(f: impl FnOnce(&mut Session, &[u8], &[u8]) -> Result<Vec<u8>>) -> bool {
    SHARED.with_borrow_mut(|s| {
        let [a, b] = std::mem::take(&mut s.input);
        let result = f(&mut s.session, &a, &b);
        let ok = result.is_ok();
        s.output = result.unwrap_or_else(|e| format!("{e:#}").into_bytes());
        ok
    })
}

#[no_mangle]
pub extern "C" fn input(slot: usize, len: usize) -> *mut u8 {
    SHARED.with_borrow_mut(|s| {
        s.input[slot] = vec![0; len];
        s.input[slot].as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn output() -> *const u8 {
    SHARED.with_borrow(|s| s.output.as_ptr())
}

#[no_mangle]
pub extern "C" fn output_len() -> usize {
    SHARED.with_borrow(|s| s.output.len())
}

#[no_mangle]
pub extern "C" fn load() -> bool {
    call(|s, a, _| s.load(a))
}

#[no_mangle]
pub extern "C" fn wanted() -> bool {
    call(|s, a, _| s.wanted(a))
}

#[no_mangle]
pub extern "C" fn read_source() -> bool {
    call(|s, a, _| s.read(a))
}

#[no_mangle]
pub extern "C" fn add() -> bool {
    call(|s, a, b| s.add(a, b))
}

#[no_mangle]
pub extern "C" fn judge() -> bool {
    call(|s, a, _| s.judge(a))
}
