//! The Excel XLL types, written from the public description of the add-in interface (64-bit layout).
//! No file of the Excel SDK is copied.

/// A number.
pub const XLTYPE_NUM: u32 = 0x0001;
/// A text of UTF-16 units; the first unit is the length.
pub const XLTYPE_STR: u32 = 0x0002;
/// A truth value.
pub const XLTYPE_BOOL: u32 = 0x0004;
/// An error code.
pub const XLTYPE_ERR: u32 = 0x0010;
/// A block of cells.
pub const XLTYPE_MULTI: u32 = 0x0040;
/// An argument that the user left out.
pub const XLTYPE_MISSING: u32 = 0x0080;
/// An empty cell.
pub const XLTYPE_NIL: u32 = 0x0100;
/// A whole number.
pub const XLTYPE_INT: u32 = 0x0800;
/// The add-in frees this value through `xlAutoFree12`.
pub const XLBIT_DLL_FREE: u32 = 0x4000;
/// Mask of the type bits without the flags.
pub const XLTYPE_MASK: u32 = 0x0FFF;

/// Error code `#VALUE!`.
pub const XLERR_VALUE: i32 = 15;
/// Error code `#NUM!`.
pub const XLERR_NUM: i32 = 36;

/// The function number of `xlGetName`.
pub const XL_GET_NAME: i32 = 9;
/// The function number of `xlfRegister`.
pub const XLF_REGISTER: i32 = 149;
/// The function number of `xlfRegister` with the bit that marks a macro sheet function call.
pub const XL_COMMAND_BIT: i32 = 0x8000;

/// The cells of a block: `rows * columns` values, row by row.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Array {
    /// First value.
    pub values: *mut Xloper12,
    /// Number of rows.
    pub rows: i32,
    /// Number of columns.
    pub columns: i32,
}

/// The value part of an `Xloper12`.
#[repr(C)]
#[expect(
    missing_debug_implementations,
    reason = "Reading a union member for Debug would require a tag that Val does not store."
)]
pub union Val {
    /// For `XLTYPE_NUM`.
    pub num: f64,
    /// For `XLTYPE_STR`.
    pub text: *mut u16,
    /// For `XLTYPE_BOOL`.
    pub xbool: i32,
    /// For `XLTYPE_ERR`.
    pub err: i32,
    /// For `XLTYPE_INT`.
    pub int: i32,
    /// For `XLTYPE_MULTI`.
    pub array: Array,
    /// Makes the union as large as the one of Excel (24 bytes).
    pub pad: [u64; 3],
}

/// The value type of Excel for worksheet arguments and results (`XLOPER12`).
#[repr(C)]
#[expect(
    missing_debug_implementations,
    reason = "The public type bits may describe foreign union values, so Debug cannot safely choose a member."
)]
pub struct Xloper12 {
    /// The value.
    pub val: Val,
    /// Type bits.
    pub xltype: u32,
}

impl Xloper12 {
    /// A value without content of the given type.
    #[must_use]
    pub fn empty(xltype: u32) -> Self {
        Self {
            val: Val { pad: [0; 3] },
            xltype,
        }
    }
    /// A number.
    #[must_use]
    pub fn num(x: f64) -> Self {
        let mut v = Self::empty(XLTYPE_NUM);
        v.val.num = x;
        v
    }
    /// A truth value.
    #[must_use]
    pub fn boolean(b: bool) -> Self {
        let mut v = Self::empty(XLTYPE_BOOL);
        v.val.xbool = i32::from(b);
        v
    }
    /// An error value.
    #[must_use]
    pub fn error(code: i32) -> Self {
        let mut v = Self::empty(XLTYPE_ERR);
        v.val.err = code;
        v
    }
    /// A text; the buffer is released by `free_result`. `None` when the text is longer than 32767 units.
    #[must_use]
    pub fn text(s: &str) -> Option<Self> {
        let units: Vec<u16> = s.encode_utf16().collect();
        if units.len() > 32767 {
            return None;
        }
        let mut buf = Vec::with_capacity(units.len() + 1);
        buf.push(u16::try_from(units.len()).ok()?);
        buf.extend(units);
        let raw = Box::into_raw(buf.into_boxed_slice());
        let mut v = Self::empty(XLTYPE_STR);
        v.val.text = raw.cast::<u16>();
        Some(v)
    }
}

/// Moves a result to the heap and marks it for `xlAutoFree12`.
#[must_use]
pub fn into_result(mut v: Xloper12) -> *mut Xloper12 {
    v.xltype |= XLBIT_DLL_FREE;
    Box::into_raw(Box::new(v))
}

/// Frees a result made by `into_result`.
///
/// # Safety
/// `p` is null or came from `into_result` and was not freed before.
pub unsafe fn free_result(p: *mut Xloper12) {
    if p.is_null() {
        return;
    }
    // SAFETY: by the contract, `p` came from `Box::into_raw`.
    let v = unsafe { Box::from_raw(p) };
    if v.xltype & XLTYPE_MASK == XLTYPE_STR {
        // SAFETY: the STR tag selects the text member.
        let t = unsafe { v.val.text };
        // SAFETY: Xloper12::text allocated a length prefix.
        let n = usize::from(unsafe { *t }) + 1;
        // SAFETY: text owns a boxed slice of n units, released exactly once.
        drop(unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(t, n)) });
    }
}
