use std::{
    alloc::{GlobalAlloc, Layout},
    ptr,
};

#[cfg(not(test))]
use ociextp::{self, OCIExtProcContext};
#[cfg(test)]
use ociextp_mock::{self as ociextp, OCIExtProcContext};

#[global_allocator]
pub static GLOBAL: OraAlloc = OraAlloc;

static mut ORA_CONTEXT: *mut OCIExtProcContext = ptr::null_mut();

pub struct OraAlloc;

#[cfg(not(test))]
pub unsafe fn init_allocator(context: *mut OCIExtProcContext) {
    unsafe {
        if ORA_CONTEXT.is_null() {
            ORA_CONTEXT = context;
        }
    }
}

unsafe impl GlobalAlloc for OraAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe {
            if ORA_CONTEXT.is_null() {
                #[cfg(test)]
                {
                    let oracle = ociextp::OracleMock::new();
                    ORA_CONTEXT = oracle.context.as_ptr();
                }
                #[cfg(not(test))]
                panic!("ORA_CONTEXT NOT INITIALIZED");
            }
            ociextp::ociepacm(ORA_CONTEXT, layout.size()) as *mut u8
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Oracle handle this
    }
}
