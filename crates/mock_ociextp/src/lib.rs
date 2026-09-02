#![allow(clippy::missing_safety_doc, dead_code)]
mod ora_bind;

use crate::ora_bind::{
    oratext, sword, ub1, ub2, ub4, OCICallbackLobWrite, OCIEnv, OCIError, OCISvcCtx,
    OCIEXTPROC_SUCCESS,
};

use std::{
    alloc::{self, Layout},
    cell::RefCell,
    collections::HashMap,
    ffi::c_void,
    ptr,
    rc::Rc,
    slice,
};

static mut ORACLE: OracleStorage = OracleStorage::new();

struct OracleStorage {
    oracle: Option<Rc<OracleMock>>,
}

impl OracleStorage {
    pub const fn new() -> Self {
        OracleStorage { oracle: None }
    }

    fn set(oracle: Rc<OracleMock>) {
        unsafe { ORACLE.oracle = Some(oracle) }
    }

    pub fn clean() {
        unsafe {
            #[allow(static_mut_refs)]
            let oracle = ORACLE.oracle.take();
            let oracle = oracle.unwrap();
            oracle.context.borrow_mut().oracle = None;
            oracle.lob_locator.borrow_mut().oracle = None;
        }
    }
}

pub struct OracleMock {
    located_mem: RefCell<HashMap<*mut u8, usize>>,
    context: RefCell<OCIExtProcContext>,
    lob_locator: RefCell<OCILobLocator>,
}

impl OracleMock {
    pub fn new() -> Rc<Self> {
        let located_mem = RefCell::new(HashMap::new());
        let context = RefCell::new(OCIExtProcContext::new());
        let lob_locator = RefCell::new(OCILobLocator::new());

        let oracle = Rc::new(OracleMock {
            located_mem,
            context,
            lob_locator,
        });

        oracle.context.borrow_mut().oracle = Some(oracle.clone());
        oracle.lob_locator.borrow_mut().oracle = Some(oracle.clone());

        OracleStorage::set(oracle.clone());

        oracle
    }

    pub fn free(&self) {
        self.context.borrow_mut().oracle = None;
        self.lob_locator.borrow_mut().oracle = None;
    }

    fn alloc(&self, amount: usize) -> *mut u8 {
        let layout = Layout::array::<u8>(amount).unwrap();

        let allocated_ptr = unsafe { alloc::alloc(layout) };

        self.located_mem.borrow_mut().insert(allocated_ptr, amount);

        allocated_ptr
    }

    fn write(&self, data_ptr: *mut u8, amount: usize) -> *mut u8 {
        unsafe {
            let ptr_in_context = self.get_by_size(amount).unwrap();
            ptr::copy(data_ptr, ptr_in_context, amount);
            ptr_in_context
        }
    }

    fn get_by_size(&self, size: usize) -> Option<*mut u8> {
        self.located_mem
            .borrow()
            .iter()
            .find_map(|(k, v)| if *v == size { Some(*k) } else { None })
    }

    fn slice_from_ptr(&self, data_ptr: *mut u8) -> Option<&[u8]> {
        unsafe {
            self.located_mem
                .borrow()
                .get(&data_ptr)
                .map(|&len| slice::from_raw_parts(data_ptr, len))
        }
    }
}

impl Drop for OracleMock {
    fn drop(&mut self) {
        for (&data_ptr, &amount) in self.located_mem.borrow_mut().iter() {
            unsafe {
                let layout = Layout::array::<u8>(amount).unwrap();
                alloc::dealloc(data_ptr, layout);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ociepgoe(
    _with_context: *mut OCIExtProcContext,
    _envh: *mut *mut OCIEnv,
    _svch: *mut *mut OCISvcCtx,
    _errh: *mut *mut OCIError,
) -> sword {
    OCIEXTPROC_SUCCESS
}

/// Allocate mem in context
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ociepacm(context: *mut OCIExtProcContext, amount: usize) -> *mut c_void {
    let context = unsafe { &*context };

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
    oracle: Option<Rc<OracleMock>>,
}

impl OCIExtProcContext {
    fn new() -> Self {
        OCIExtProcContext { oracle: None }
    }

    fn alloc(&self, amount: usize) -> *mut u8 {
        self.oracle.as_ref().unwrap().alloc(amount)
    }
}

impl Default for OCIExtProcContext {
    fn default() -> Self {
        Self::new()
    }
}

pub struct OCILobLocator {
    oracle: Option<Rc<OracleMock>>,
    mem_ptr: *mut u8,
}

impl OCILobLocator {
    fn new() -> Self {
        OCILobLocator {
            oracle: None,
            mem_ptr: ptr::null_mut(),
        }
    }

    fn write_data(&mut self, data_ptr: *mut u8, amount: usize) {
        self.mem_ptr = self.oracle.as_ref().unwrap().write(data_ptr, amount);
    }

    pub fn inner(&self) -> &[u8] {
        self.oracle
            .as_ref()
            .unwrap()
            .slice_from_ptr(self.mem_ptr)
            .unwrap()
    }
}

impl Default for OCILobLocator {
    fn default() -> Self {
        Self::new()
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

#[cfg(test)]
mod test {
    use std::ffi::{c_uchar, c_uint};

    use crate::ora_bind::{OCI_ONE_PIECE, SQLCS_IMPLICIT};

    use super::*;

    #[cfg(miri)]
    #[test]
    fn correct_deallocation() {
        let oracle = OracleMock::new();

        unsafe {
            ociepacm(oracle.context.borrow_mut().as_mut_ptr(), 15);
            ociepacm(oracle.context.borrow_mut().as_mut_ptr(), 42);
        }

        OracleStorage::clean();
    }

    #[test]
    fn correct_write() {
        let oracle = OracleMock::new();
        let data = &[1u8; 15];
        let data_len = data.len();

        let context_data_ptr = unsafe {
            let context_data_ptr =
                ociepacm(oracle.context.borrow_mut().as_mut_ptr(), data_len) as *mut u8;
            ptr::copy(data as *const u8, context_data_ptr, data_len);

            context_data_ptr as *mut c_void
        };

        unsafe {
            OCILobWrite(
                ptr::null_mut(),
                ptr::null_mut(),
                oracle.lob_locator.as_ptr(),
                &mut (data_len as u32),
                1,
                context_data_ptr,
                data_len as c_uint,
                OCI_ONE_PIECE as c_uchar,
                ptr::null_mut(),
                None,
                0,
                SQLCS_IMPLICIT as c_uchar,
            );
        }

        assert_eq!(data, oracle.lob_locator.borrow().inner());

        OracleStorage::clean();
    }

    trait AsMutPtr {
        fn as_mut_ptr(&mut self) -> *mut Self {
            self as *mut Self
        }
    }

    impl AsMutPtr for OCIExtProcContext {}
    impl AsMutPtr for OCILobLocator {}
}
