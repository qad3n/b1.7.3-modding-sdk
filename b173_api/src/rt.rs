use mod_protocol::abi::{self, GuestCall, GuestReply, HostCall, HostReply, LogLevel};
use mod_protocol::wire;

#[link(wasm_import_module = "b173")]
unsafe extern "C" {
    fn host_call(pointer: u32, length: u32) -> u64;
    fn host_log(level: u32, pointer: u32, length: u32);
}

unsafe extern "Rust" {
    fn __b173_main(ctx: &mut crate::RegisterCtx) -> crate::Result<()>;
}

#[unsafe(no_mangle)]
pub extern "C" fn b173_abi() -> u32 { abi::ABI_VERSION }

// boxed slices rebuild from pointer and length
#[unsafe(no_mangle)]
pub extern "C" fn b173_alloc(length: u32) -> u32
{
    Box::into_raw(vec![0u8; length as usize].into_boxed_slice()) as *mut u8 as u32
}

// SAFETY: the pair names one untaken boxed slice
unsafe fn take(pointer: u32, length: u32) -> Box<[u8]>
{
    // SAFETY: the pair names a live boxed slice
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer as *mut u8, length as usize)) }
}

#[unsafe(no_mangle)]
pub extern "C" fn b173_free(pointer: u32, length: u32)
{
    // SAFETY: same pair from b173_alloc or b173_dispatch
    drop(unsafe { take(pointer, length) });
}

fn leak(bytes: Vec<u8>) -> u64
{
    let bytes: Box<[u8]> = bytes.into_boxed_slice();
    let length: u32 = bytes.len() as u32;

    abi::packBuffer(Box::into_raw(bytes) as *mut u8 as u32, length)
}

#[unsafe(no_mangle)]
pub extern "C" fn b173_dispatch(pointer: u32, length: u32) -> u64
{
    // SAFETY: the host wrote length bytes at pointer
    let bytes: &[u8] = unsafe { std::slice::from_raw_parts(pointer as *const u8, length as usize) };
    let reply: GuestReply = match wire::decode::<GuestCall>(bytes)
    {
        Ok(call) => crate::dispatch::handle(call),
        Err(error) => GuestReply::Error(format!("bad guest call: {error}")),
    };
    match reply
    {
        GuestReply::Unit => 0,
        reply => leak(wire::encode(&reply)),
    }
}

pub fn call(request: impl Into<HostCall>) -> HostReply
{
    let request: HostCall = request.into();
    let bytes: Vec<u8> = wire::encode(&request);
    // SAFETY: the host only reads the request bytes
    let packed: u64 = unsafe { host_call(bytes.as_ptr() as u32, bytes.len() as u32) };
    let (pointer, length): (u32, u32) = abi::unpackBuffer(packed);
    // SAFETY: the host filled a b173_alloc buffer
    let reply: Box<[u8]> = unsafe { take(pointer, length) };
    wire::decode(&reply).unwrap_or_else(|error| HostReply::Error(format!("bad host reply: {error}")))
}

thread_local! {
    static REPORTED: std::cell::RefCell<std::collections::HashSet<String>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

pub(crate) fn fire(request: impl Into<HostCall>)
{
    let reason: String = match call(request)
    {
        HostReply::Unit => return,
        HostReply::Error(reason) => reason,
        other => format!("unexpected host reply {other:?}"),
    };

    report(reason);
}

pub(crate) fn logged(reply: HostReply) -> HostReply
{
    if let HostReply::Error(reason) = &reply
    {
        report(reason.clone());
    }

    reply
}

fn report(reason: String)
{
    let fresh: bool = REPORTED.with(|reported| reported.borrow_mut().insert(reason.clone()));
    if fresh
    {
        log(LogLevel::Warn, &reason);
    }
}

pub fn log(level: LogLevel, message: &str)
{
    let level: u32 = match level
    {
        LogLevel::Info => 0,
        LogLevel::Warn => 1,
        LogLevel::Error => 2,
    };
    // SAFETY: the host only reads the message bytes
    unsafe { host_log(level, message.as_ptr() as u32, message.len() as u32) };
}

pub(crate) fn runMain(ctx: &mut crate::RegisterCtx) -> crate::Result<()>
{
    std::panic::set_hook(Box::new(|info| log(LogLevel::Error, &format!("panic: {info}"))));
    // SAFETY: mod_main defines the symbol
    unsafe { __b173_main(ctx) }
}
