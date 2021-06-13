pub mod bitmap;
pub mod frame;
pub mod logger;
pub mod optics;
#[macro_use]
pub mod configparsing;
pub mod bbox;
pub mod color;
pub mod debug;
pub mod microfacet;
pub mod mipmap;
pub mod pmf;
pub mod random;
pub mod ray;
pub mod records;
pub mod spectrum;
pub mod transform;
pub mod vector;
pub mod warp;

// Defining the Float,Int and Uint type that will later be made compilation dependent
#[cfg(not(feature = "double_precision"))]
pub type Float = f32;
#[cfg(feature = "double_precision")]
pub type Float = f64;

#[cfg(not(feature = "double_precision"))]
use std::f32;
#[cfg(not(feature = "double_precision"))]
use std::f32::consts;
#[cfg(feature = "double_precision")]
use std::f64;
#[cfg(feature = "double_precision")]
use std::f64::consts;
use std::fmt::Debug;

pub type Int = i32;
pub type UInt = u32;

pub const PI: Float = consts::PI;
pub const PI_2: Float = consts::FRAC_PI_2;
pub const PI_4: Float = consts::FRAC_PI_4;
pub const INV_PI: Float = consts::FRAC_1_PI;
pub const INV_2PI: Float = 1.0 / (2.0 * PI);
pub const INV_4PI: Float = 1.0 / (4.0 * PI);
pub const INV_SQRT_PI: Float = 0.5 * consts::FRAC_2_SQRT_PI;

pub const INF: Float = Float::INFINITY;
pub const NEG_INF: Float = Float::NEG_INFINITY;

#[repr(C)]
#[derive(Hash)]
pub struct Ptr<T> {
    ptr: *mut T,
}

impl<T> Debug for Ptr<T>
where
    T: Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.as_pointer().is_null() {
            f.debug_struct("Null pointer").finish()
        } else {
            f.debug_struct("Valid pointer")
                .field("address : ", &self.ptr)
                .finish()
        }
    }
}

unsafe impl<T> Send for Ptr<T> {}
unsafe impl<T> Sync for Ptr<T> {}

impl<T> Ptr<T> {
    pub unsafe fn new(ptr: *mut T) -> Ptr<T> {
        debug_assert!(!ptr.is_null());
        Ptr { ptr: ptr }
    }

    pub fn null() -> Ptr<T> {
        Ptr {
            ptr: std::ptr::null_mut(),
        }
    }

    #[inline(always)]
    pub fn as_pointer(&self) -> *mut T {
        self.ptr
    }
}

impl<T> std::ops::Deref for Ptr<T> {
    type Target = T;

    #[inline(always)]
    fn deref(&self) -> &T {
        unsafe { &*self.ptr }
    }
}

impl<T> std::ops::DerefMut for Ptr<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.ptr }
    }
}

impl<T> Copy for Ptr<T> {}
impl<T> Clone for Ptr<T> {
    #[inline(always)]
    fn clone(&self) -> Ptr<T> {
        *self
    }
}

impl<T> PartialEq for Ptr<T> {
    fn eq(&self, other: &Ptr<T>) -> bool {
        self.ptr == other.ptr
    }
}
