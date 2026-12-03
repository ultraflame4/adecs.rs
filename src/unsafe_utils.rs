#[inline]
#[allow(invalid_reference_casting)]
pub unsafe fn cast_ref_to_mut<T: ?Sized>(v: &T) -> &mut T {
    unsafe { &mut *(v as *const T as *mut T) }
}
