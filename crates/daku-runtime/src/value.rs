//! NaN-Boxing 64-bit value representation (`DakuValue`).
//!
//! Layout (IEEE-754 quiet NaN space):
//! - Any bit pattern where `(bits & QNAN) != QNAN` is a raw `f64`.
//! - Quiet NaN tagged values use the upper 16 bits as a tag and lower 48 bits as payload:
//!   - `TAG_INT`   (0x7FF9): 32-bit signed integer payload
//!   - `TAG_BOOL`  (0x7FFA): 0 = false, 1 = true
//!   - `TAG_NULL`  (0x7FFB): null
//!   - `TAG_UNDEF` (0x7FFC): undefined
//!   - `TAG_OBJ`   (0x7FFD): 48-bit heap handle (index into Daku GC heap)
//!   - `TAG_ARR`   (0x7FFE): 48-bit heap handle (array)
//!   - `TAG_STR`   (0x7FFF): 48-bit heap handle (string)

pub type RawValue = u64;

const QNAN: u64 = 0x7FF8_0000_0000_0000;
const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
const PAYLOAD_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

const TAG_INT: u64 = 0x7FF9_0000_0000_0000;
const TAG_BOOL: u64 = 0x7FFA_0000_0000_0000;
const TAG_NULL: u64 = 0x7FFB_0000_0000_0000;
const TAG_UNDEF: u64 = 0x7FFC_0000_0000_0000;
const TAG_OBJ: u64 = 0x7FFD_0000_0000_0000;
const TAG_ARR: u64 = 0x7FFE_0000_0000_0000;
const TAG_STR: u64 = 0x7FFF_0000_0000_0000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct DakuValue(pub u64);

impl DakuValue {
    #[inline]
    pub const fn undefined() -> Self {
        Self(TAG_UNDEF)
    }

    #[inline]
    pub const fn null() -> Self {
        Self(TAG_NULL)
    }

    #[inline]
    pub const fn from_bool(b: bool) -> Self {
        Self(TAG_BOOL | if b { 1 } else { 0 })
    }

    #[inline]
    pub fn from_i64(n: i64) -> Self {
        if n >= i32::MIN as i64 && n <= i32::MAX as i64 {
            Self(TAG_INT | ((n as u32) as u64))
        } else {
            Self::from_f64(n as f64)
        }
    }

    #[inline]
    pub fn from_f64(f: f64) -> Self {
        Self(f.to_bits())
    }

    #[inline]
    pub const fn from_obj(handle: u32) -> Self {
        Self(TAG_OBJ | (handle as u64))
    }

    #[inline]
    pub const fn from_arr(handle: u32) -> Self {
        Self(TAG_ARR | (handle as u64))
    }

    #[inline]
    pub const fn from_str(handle: u32) -> Self {
        Self(TAG_STR | (handle as u64))
    }

    #[inline]
    pub fn is_f64(self) -> bool {
        (self.0 & QNAN) != QNAN
    }

    #[inline]
    pub fn as_f64(self) -> Option<f64> {
        if self.is_f64() {
            Some(f64::from_bits(self.0))
        } else if self.tag() == TAG_INT {
            Some((self.0 as u32 as i32) as f64)
        } else {
            None
        }
    }

    #[inline]
    pub fn as_i64(self) -> Option<i64> {
        if self.tag() == TAG_INT {
            Some((self.0 as u32 as i32) as i64)
        } else if self.is_f64() {
            Some(f64::from_bits(self.0) as i64)
        } else {
            None
        }
    }

    #[inline]
    pub fn as_bool(self) -> Option<bool> {
        if self.tag() == TAG_BOOL {
            Some((self.0 & 1) != 0)
        } else {
            None
        }
    }

    #[inline]
    pub fn as_obj(self) -> Option<u32> {
        if self.tag() == TAG_OBJ {
            Some((self.0 & PAYLOAD_MASK) as u32)
        } else {
            None
        }
    }

    #[inline]
    pub fn as_arr(self) -> Option<u32> {
        if self.tag() == TAG_ARR {
            Some((self.0 & PAYLOAD_MASK) as u32)
        } else {
            None
        }
    }

    #[inline]
    pub fn as_str(self) -> Option<u32> {
        if self.tag() == TAG_STR {
            Some((self.0 & PAYLOAD_MASK) as u32)
        } else {
            None
        }
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0 == TAG_NULL
    }

    #[inline]
    pub fn is_undefined(self) -> bool {
        self.0 == TAG_UNDEF
    }

    #[inline]
    const fn tag(self) -> u64 {
        self.0 & TAG_MASK
    }
}
