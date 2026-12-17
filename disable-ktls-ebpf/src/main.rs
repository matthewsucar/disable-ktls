#![no_std]
#![no_main]

use aya_ebpf::{macros::cgroup_sockopt, programs::SockoptContext};
use aya_log_ebpf::info;

const TCP_ULP: i32 = 31; //linux/tcp.h
const SOL_TCP: i32 = 6; //netinet/tcp.h

#[cgroup_sockopt(setsockopt)]
pub fn disable_ktls(ctx: SockoptContext) -> i32 {
    match try_disable_ktls(ctx) {
        Ok(ret) => ret,
        Err(ret) => ret,
    }
}

fn try_disable_ktls(ctx: SockoptContext) -> Result<i32, i32> {
    info!(&ctx, "setsockopt called");
       let sockopt = unsafe { &mut *ctx.sockopt };

    if sockopt.level != SOL_TCP && sockopt.optname != TCP_ULP {
        return Ok(1); //1 -> allow, 0->eperm
    }

    let optval = unsafe { (*sockopt).__bindgen_anon_2.optval } as *const u8;
    let optval_end = unsafe { (*sockopt).__bindgen_anon_3.optval_end } as *const u8;
    if unsafe { optval.add(3) } > optval_end {
        return Ok(1);
    }
    let val = unsafe { core::slice::from_raw_parts(optval, 3) };
    if val ==b"tls" {
        return Ok(0);
    }
    Ok(1)
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(link_section = "license")]
#[unsafe(no_mangle)]
static LICENSE: [u8; 13] = *b"Dual MIT/GPL\0";
