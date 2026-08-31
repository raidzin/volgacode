#![allow(clippy::missing_safety_doc)]
mod ora_bind;

use crate::ora_bind::{
    OCICallbackLobWrite, OCIEXTPROC_SUCCESS, OCIEnv, OCIError, OCISvcCtx, oratext, sword, ub1, ub2,
    ub4,
};

use std::{
    alloc::{self, Layout},
    collections::HashMap,
    ffi::c_void,
    ptr,
};

static mut CONTEXT: Option<*mut OCIExtProcContext> = None;

#[unsafe(no_mangle)]
pub extern "C" fn ociepgoe(
    with_context: *mut OCIExtProcContext,
    _envh: *mut *mut OCIEnv,
    _svch: *mut *mut OCISvcCtx,
    _errh: *mut *mut OCIError,
) -> sword {
    unsafe { CONTEXT = Some(with_context) }

    OCIEXTPROC_SUCCESS
}

/// Allocate mem in context
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ociepacm(context: *mut OCIExtProcContext, amount: usize) -> *mut c_void {
    let context = unsafe { &mut *context };

    context.alloc(amount) as *mut c_void
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OCILobWrite(
    _svchp: *mut OCISvcCtx,
    _errhp: *mut OCIError,
    locp: *mut OCILobLocator,
    _amtp: *mut ub4,
    _offset: ub4,
    bufp: *mut ::std::os::raw::c_void,
    buflen: ub4,
    _piece: ub1,
    _ctxp: *mut ::std::os::raw::c_void,
    _cbfp: OCICallbackLobWrite,
    _csid: ub2,
    _csfrm: ub1,
) -> sword {
    let locator = unsafe { &mut *locp };

    locator.write_data(bufp as *mut u8, buflen as usize);

    OCIEXTPROC_SUCCESS
}

#[unsafe(no_mangle)]
pub extern "C" fn ociepmsg(
    _with_context: *mut OCIExtProcContext,
    _error_number: ::std::os::raw::c_int,
    _error_message: *mut oratext,
    _len: usize,
) -> sword {
    OCIEXTPROC_SUCCESS
}

pub struct OCIExtProcContext {
    located_mem: HashMap<*mut u8, usize>,
}

impl OCIExtProcContext {
    pub fn new() -> Self {
        OCIExtProcContext {
            located_mem: HashMap::new(),
        }
    }

    fn alloc(&mut self, amount: usize) -> *mut u8 {
        let layout = Layout::array::<u8>(amount).unwrap();

        let allocated_ptr = unsafe { alloc::alloc(layout) };

        self.located_mem.insert(allocated_ptr, amount);

        allocated_ptr
    }

    fn get_by_size(&mut self, size: usize) -> Option<*mut u8> {
        self.located_mem
            .iter()
            .find_map(|(k, v)| if *v == size { Some(*k) } else { None })
            .inspect(|key| {
                self.located_mem.remove(key);
            })
    }
}

impl Default for OCIExtProcContext {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for OCIExtProcContext {
    fn drop(&mut self) {
        for (&data_ptr, &amount) in self.located_mem.iter() {
            unsafe {
                let layout = Layout::array::<u8>(amount).unwrap();
                alloc::dealloc(data_ptr, layout);
            }
        }
    }
}

pub struct OCILobLocator {
    inner_ptr: *mut u8,
    len: usize,
}

impl OCILobLocator {
    pub fn new() -> Self {
        OCILobLocator {
            inner_ptr: ptr::null_mut(),
            len: 0,
        }
    }

    fn write_data(&mut self, data_ptr: *mut u8, amount: usize) {
        let ptr_in_context = unsafe {
            let context = &mut *CONTEXT.unwrap();
            context.get_by_size(amount)
        }
        .unwrap();

        self.inner_ptr = ptr_in_context;

        unsafe {
            dbg!(data_ptr);
            ptr::copy(data_ptr, self.inner_ptr, amount);
        };

        self.len = amount;
    }

    pub fn inner(&self) -> (*const u8, usize) {
        unsafe {
            let Some(context) = CONTEXT else { panic!() };

            if context.is_null() {
                panic!()
            }

            (self.inner_ptr, self.len)
        }
    }
}

impl Default for OCILobLocator {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for OCILobLocator {
    fn drop(&mut self) {
        if !self.inner_ptr.is_null() {
            unsafe {
                Vec::from_raw_parts(self.inner_ptr, self.len, self.len);
            }
        }
    }
}

pub trait InOutRaw<T> {
    fn into_raw(inner: T) -> *mut T {
        Box::into_raw(Box::new(inner))
    }

    unsafe fn from_raw(self_ptr: *mut T) -> T {
        unsafe { *Box::from_raw(self_ptr) }
    }
}

impl<T> InOutRaw<T> for OCIExtProcContext {}
impl<T> InOutRaw<T> for OCILobLocator {}

#[cfg(all(test, miri))]
mod test {
    use super::*;

    trait AsMutPtr {
        fn as_mut_ptr(&mut self) -> *mut Self {
            self as *mut Self
        }
    }

    impl AsMutPtr for OCIExtProcContext {}
    impl AsMutPtr for OCILobLocator {}

    #[test]
    fn correct_deallocation() {
        let mut context = OCIExtProcContext::new();

        unsafe {
            ociepacm(context.as_mut_ptr(), 15);
            ociepacm(context.as_mut_ptr(), 42);
        }
    }

    #[test]
    fn drop_empty_lob_locator() {
        let _lob_locator = OCILobLocator::new();
    }
}
