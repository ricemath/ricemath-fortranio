//! Excel XLL add-in of ricemath-fortranio. It registers one worksheet function, `RM.FORTRANIO.<NAME>`,
//! for each function of the C library that takes and gives numbers or text. An error gives `#VALUE!` or `#NUM!`;
//! no panic crosses the boundary to Excel.
#![expect(clippy::borrow_as_ptr, reason = "kept from before lint standard v1")]
#![expect(
    clippy::indexing_slicing,
    reason = "numeric code over fixed-size buffers; each index follows a checked length"
)]
use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

pub mod abi;
pub mod funcs;

use abi::{XL_GET_NAME, XLF_REGISTER, XLTYPE_MASK, XLTYPE_NUM, XLTYPE_STR, Xloper12};

/// The call-back of Excel: function number, argument count, argument pointers, result.
pub type Callback = unsafe extern "system" fn(i32, i32, *mut *mut Xloper12, *mut Xloper12) -> i32;

/// Function number of `xlFree`.
const XL_FREE: i32 = 0x4000;

fn registration_text(s: &str) -> Xloper12 {
    // Texts of the table are short; a longer one is cut by Excel anyway.
    Xloper12::text(s).unwrap_or_else(|| Xloper12::empty(abi::XLTYPE_MISSING))
}

/// Registers every function of the table through `call`. Returns the number of functions registered.
///
/// # Safety
/// `call` behaves as the call-back of Excel.
pub unsafe fn register_all(call: Callback) -> usize {
    let mut module = Xloper12::empty(abi::XLTYPE_NIL);
    // SAFETY: `call` is the call-back of Excel; the result slot is writable.
    let status = unsafe { call(XL_GET_NAME, 0, core::ptr::null_mut(), &mut module) };
    if status != 0 {
        return 0;
    }
    let mut done = 0;
    for def in funcs::FUNCTIONS {
        let arity = def.args.len();
        let type_text: String = "Q".repeat(arity + 1);
        let names: Vec<&str> = def.args.iter().map(|a| a.0).collect();
        let mut items: Vec<Xloper12> = vec![Xloper12::empty(abi::XLTYPE_NIL)];
        items[0] = registration_text(def.export);
        items.push(registration_text(&type_text));
        items.push(registration_text(def.name));
        items.push(registration_text(&names.join(",")));
        items.push(Xloper12::num(1.0));
        items.push(registration_text("RM Fortranio"));
        items.push(Xloper12::empty(abi::XLTYPE_MISSING));
        items.push(Xloper12::empty(abi::XLTYPE_MISSING));
        items.push(registration_text(def.help));
        for a in def.args {
            items.push(registration_text(a.1));
        }
        // The module name comes first, as `xlGetName` gave it.
        let mut ptrs: Vec<*mut Xloper12> = Vec::with_capacity(items.len() + 1);
        ptrs.push(&raw mut module);
        for it in &mut items {
            ptrs.push(core::ptr::from_mut(it));
        }
        let mut res = Xloper12::empty(abi::XLTYPE_NIL);
        let count = i32::try_from(ptrs.len()).unwrap_or(0);
        // SAFETY: `ptrs` holds `count` valid pointers that live through the call.
        let s = unsafe { call(XLF_REGISTER, count, ptrs.as_mut_ptr(), &mut res) };
        if s == 0 {
            done += 1;
        }
        free_text(&mut items);
    }
    let mut p: *mut Xloper12 = &raw mut module;
    let mut dummy = Xloper12::empty(abi::XLTYPE_NIL);
    // SAFETY: frees the module name that Excel gave.
    unsafe { call(XL_FREE, 1, &raw mut p, &mut dummy) };
    done
}

fn free_text(items: &mut [Xloper12]) {
    for it in items {
        if it.xltype & XLTYPE_MASK == XLTYPE_STR {
            let mut moved = Xloper12::empty(XLTYPE_NUM);
            core::mem::swap(&mut moved, it);
            moved.xltype |= abi::XLBIT_DLL_FREE;
            // SAFETY: the text was made by `Xloper12::text` and is released once; the box is rebuilt from the value.
            unsafe { abi::free_result(Box::into_raw(Box::new(moved))) };
        }
    }
}

#[cfg(windows)]
mod host {
    use super::Callback;
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut core::ffi::c_void;
        fn GetProcAddress(
            module: *mut core::ffi::c_void,
            name: *const u8,
        ) -> *mut core::ffi::c_void;
    }
    /// The call-back that Excel offers to its add-ins.
    pub(crate) fn callback() -> Option<Callback> {
        // SAFETY: both functions are part of Windows; the name is zero ended.
        unsafe {
            let h = GetModuleHandleW(core::ptr::null());
            let p = GetProcAddress(h, c"MdCallBack12".as_ptr().cast());
            if p.is_null() {
                None
            } else {
                Some(core::mem::transmute::<*mut core::ffi::c_void, Callback>(p))
            }
        }
    }
}

#[cfg(not(windows))]
mod host {
    use super::Callback;
    /// There is no Excel outside Windows.
    pub(crate) fn callback() -> Option<Callback> {
        None
    }
}

/// Called by Excel when it loads the add-in. Gives 1.
#[unsafe(no_mangle)]
pub extern "system" fn xlAutoOpen() -> i32 {
    let _ = catch_unwind(|| {
        if let Some(cb) = host::callback() {
            // SAFETY: the call-back comes from the host program.
            unsafe { register_all(cb) };
        }
    });
    1
}

/// Called by Excel when it unloads the add-in. Gives 1.
#[unsafe(no_mangle)]
pub extern "system" fn xlAutoClose() -> i32 {
    1
}

/// Called by Excel to release a result that has the bit `xlbitDLLFree`.
///
/// # Safety
/// `p` is a result that one of the functions of this add-in gave.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn xlAutoFree12(p: *mut Xloper12) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: by the contract, the value came from `into_result`.
        unsafe { abi::free_result(p) }
    }));
}

fn guarded(index: usize, ptrs: &[*const Xloper12]) -> *mut Xloper12 {
    // SAFETY: Excel passes valid values or null.
    catch_unwind(AssertUnwindSafe(|| unsafe { funcs::entry(index, ptrs) }))
        .unwrap_or_else(|_| abi::into_result(Xloper12::error(abi::XLERR_VALUE)))
}

macro_rules! export {
    ($index:expr, $name:ident $(, $a:ident)*) => {
        /// Worksheet function; see the table in `funcs::FUNCTIONS`.
        ///
        /// # Safety
        /// Each argument is null or a valid `Xloper12`.
        #[unsafe(no_mangle)]
        pub unsafe extern "system" fn $name($($a: *const Xloper12),*) -> *mut Xloper12 {
            guarded($index, &[$($a),*])
        }
    };
}

export!(0, rm_xll_parse_real_free, a);
export!(1, rm_xll_parse_real_field, a, b, c, d, e);
export!(2, rm_xll_parse_int_field, a, b, c);
export!(3, rm_xll_parse_logical_field, a, b);
export!(4, rm_xll_digits_fixed, a, b);
export!(5, rm_xll_format_write, a, b, c, d, e);
export!(6, rm_xll_format_read, a, b, c);
export!(7, rm_xll_fixed_columns, a, b, c);
export!(8, rm_xll_compare_text, a, b, c, d);
export!(9, rm_xll_compare_ranges, a, b, c, d);
export!(10, rm_xll_last_error);
