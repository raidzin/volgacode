#![feature(allocator_api)]
#![allow(clippy::missing_safety_doc, dead_code)]

mod alloc_mock;

use std::{boxed, cell::RefCell, collections, ffi::c_void, hash::RandomState, ptr, rc, slice, vec};

pub use ociextp::{
    OCI_ONE_PIECE, OCICallbackLobWrite, OCIEXTPROC_ERROR, OCIEXTPROC_SUCCESS, OCIEnv, OCIError,
    OCISvcCtx, SQLCS_IMPLICIT, oratext, sword, ub1, ub2, ub4,
};
use uuid::Uuid;

use crate::alloc_mock::BumpAllocator;

pub static mut ORACLE: OracleStorage = OracleStorage::new();
static ALLOC: BumpAllocator = BumpAllocator::new();

type HashMap<K, V> = collections::HashMap<K, V, RandomState, &'static BumpAllocator>;
type Rc<T> = rc::Rc<T, &'static BumpAllocator>;
type Box<T> = boxed::Box<T, &'static BumpAllocator>;
type Vec<T> = vec::Vec<T, &'static BumpAllocator>;
type OraMock = Rc<OracleMock>;

pub struct OracleStorage {
    pub oracle: Option<OraMock>,
}

impl OracleStorage {
    const fn new() -> Self {
        OracleStorage { oracle: None }
    }

    unsafe fn is_init() -> sword {
        unsafe {
            #[allow(static_mut_refs)]
            if ORACLE.oracle.is_some() {
                OCIEXTPROC_SUCCESS
            } else {
                OCIEXTPROC_ERROR
            }
        }
    }

    unsafe fn set(oracle: OraMock) {
        unsafe { ORACLE.oracle = Some(oracle) }
    }
}

#[repr(Rust, packed(8))]
pub struct OracleMock {
    located_mem: RefCell<HashMap<*mut u8, usize>>,
    owned_mem: RefCell<HashMap<Uuid, *mut u8>>,
    pub context: RefCell<OCIExtProcContext>,
    pub lob_locator: RefCell<OCILobLocator>,
}

impl OracleMock {
    pub fn new() -> OraMock {
        let located_mem = RefCell::new(HashMap::new_in(&ALLOC));
        let owned_mem = RefCell::new(HashMap::new_in(&ALLOC));
        let context = RefCell::new(OCIExtProcContext::new());
        let lob_locator = RefCell::new(OCILobLocator::new());

        let oracle = Rc::try_new_in(
            OracleMock {
                located_mem,
                owned_mem,
                context,
                lob_locator,
            },
            &ALLOC,
        )
        .unwrap();

        oracle.context.borrow_mut().oracle = Some(oracle.clone());
        oracle.lob_locator.borrow_mut().oracle = Some(oracle.clone());

        unsafe {
            OracleStorage::set(oracle.clone());
        }

        oracle
    }

    pub fn free(&self) {
        unsafe {
            #[allow(static_mut_refs)]
            ORACLE.oracle.take();
            self.reset();
        }
    }

    fn reset(&self) {
        self.context.borrow_mut().oracle = None;
        self.lob_locator.borrow_mut().oracle = None;
    }

    fn alloc(&self, amount: usize) -> *mut u8 {
        let allocated_ptr = Vec::<u8>::with_capacity_in(amount, &ALLOC).leak().as_ptr() as *mut u8;

        self.located_mem.borrow_mut().insert(allocated_ptr, amount);

        allocated_ptr
    }

    unsafe fn write(&self, data_ptr: *mut u8, amount: usize, owner: Uuid) -> *mut u8 {
        unsafe {
            let ptr_in_context = self.alloc(amount);
            ptr::copy(data_ptr, ptr_in_context, amount);
            self.owned_mem.borrow_mut().insert(owner, ptr_in_context);

            ptr_in_context
        }
    }

    fn get_by_owner(&self, owner: &Uuid) -> Option<*mut u8> {
        self.owned_mem.borrow().get(owner).copied()
    }

    fn get_owned(&self, owner: &Uuid) -> Option<&[u8]> {
        unsafe {
            let ptr = self.get_by_owner(owner)?;

            self.located_mem
                .borrow()
                .get(&ptr)
                .map(|&len| slice::from_raw_parts(ptr, len))
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ociepgoe(
    _with_context: *mut OCIExtProcContext,
    _envh: *mut *mut OCIEnv,
    _svch: *mut *mut OCISvcCtx,
    _errh: *mut *mut OCIError,
) -> sword {
    unsafe { OracleStorage::is_init() }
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
    bufp: *mut std::ffi::c_void,
    buflen: ub4,
    _piece: ub1,
    _ctxp: *mut std::ffi::c_void,
    _cbfp: OCICallbackLobWrite,
    _csid: ub2,
    _csfrm: ub1,
) -> sword {
    let locator = unsafe { &mut ptr::read_unaligned(locp) };

    unsafe {
        locator.write_data(bufp as *mut u8, buflen as usize);
    }

    OCIEXTPROC_SUCCESS
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ociepmsg(
    _with_context: *mut OCIExtProcContext,
    _error_number: ::std::os::raw::c_int,
    _error_message: *mut oratext,
    _len: usize,
) -> sword {
    OCIEXTPROC_SUCCESS
}

pub struct OCIExtProcContext {
    oracle: Option<OraMock>,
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
    oracle: Option<OraMock>,
    uuid: Uuid,
}

impl OCILobLocator {
    fn new() -> Self {
        OCILobLocator {
            oracle: None,
            uuid: Uuid::new_v4(),
        }
    }

    unsafe fn write_data(&mut self, data_ptr: *mut u8, amount: usize) {
        unsafe {
            self.oracle
                .as_ref()
                .unwrap()
                .write(data_ptr, amount, self.uuid);
        }
    }

    pub fn inner(&self) -> &[u8] {
        self.oracle.as_ref().unwrap().get_owned(&self.uuid).unwrap()
    }
}

impl Default for OCILobLocator {
    fn default() -> Self {
        Self::new()
    }
}

pub trait InOutRaw<T> {
    fn into_raw(inner: T) -> *mut T {
        let (ptr, _) = Box::into_raw_with_allocator(Box::new_in(inner, &ALLOC));
        ptr
    }

    unsafe fn from_raw(self_ptr: *mut T) -> T {
        unsafe { *Box::from_raw_in(self_ptr, &ALLOC) }
    }
}

impl<T> InOutRaw<T> for OCIExtProcContext {}
impl<T> InOutRaw<T> for OCILobLocator {}

#[cfg(test)]
mod test {
    use std::ffi::{c_uchar, c_uint};

    use ociextp::{OCI_ONE_PIECE, SQLCS_IMPLICIT};

    use super::*;

    #[cfg(miri)]
    #[test]
    fn correct_deallocation() {
        let oracle = OracleMock::new();

        unsafe {
            ociepacm(oracle.context.borrow_mut().as_mut_ptr(), 15);
            ociepacm(oracle.context.borrow_mut().as_mut_ptr(), 42);
        }

        oracle.free();
    }

    #[test]
    fn correct_write() {
        let oracle = OracleMock::new();
        let data = &[1u8; 15];
        let data_len = data.len();

        unsafe {
            OCILobWrite(
                ptr::null_mut(),
                ptr::null_mut(),
                oracle.lob_locator.as_ptr(),
                &mut (data_len as u32),
                1,
                (data as *const u8) as *mut c_void,
                data_len as c_uint,
                OCI_ONE_PIECE as c_uchar,
                ptr::null_mut(),
                None,
                0,
                SQLCS_IMPLICIT as c_uchar,
            );
        }

        assert_eq!(data, oracle.lob_locator.borrow().inner());

        oracle.free();
    }

    trait AsMutPtr {
        fn as_mut_ptr(&mut self) -> *mut Self {
            self as *mut Self
        }
    }

    impl AsMutPtr for OCIExtProcContext {}
    impl AsMutPtr for OCILobLocator {}
}
