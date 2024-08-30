use std::{ffi::c_void, ptr::NonNull};

use objc2::{rc::Retained, ClassType};
use objc2_core_ml::{MLFeatureValue, MLMultiArray, MLMultiArrayDataType};
use objc2_foundation::{NSArray, NSNumber};

use super::CoreMLError;

pub struct MultiArray {
    inner: Retained<MLMultiArray>,
}

impl MultiArray {
    pub fn new(inner: Retained<MLMultiArray>) -> Self {
        Self { inner }
    }

    pub unsafe fn from_u32_slice_1d(data: &[u32]) -> Result<MultiArray, CoreMLError> {
        // If any of the values are larger than i32, we can't convert them to NSNumber.
        if data.iter().any(|&x| x > i32::MAX as u32) {
            return Err(CoreMLError::U32ValueTooLarge);
        }

        let shape = NSArray::<NSNumber>::from_id_slice(&[
            NSNumber::new_i64(1),
            NSNumber::new_i64(data.len() as i64),
        ]);

        // Reference: https://github.com/chromium/chromium/blob/816c8413734a16cf3edca15ecffb9b16e93d59ae/services/webnn/coreml/graph_impl_coreml.mm#L109
        //
        // For example, given a 4D input `shape`, its strides would be as follows:
        // [
        //   shape[1] * shape[2] * shape[3],
        //   shape[2] * shape[3],
        //   shape[3],
        //   1
        // ];
        let strides = NSArray::<NSNumber>::from_id_slice(&[
            NSNumber::new_u64(data.len() as u64),
            // The last stride is always 1.
            NSNumber::new_u64(1),
        ]);

        let multi_array =
            MLMultiArray::initWithDataPointer_shape_dataType_strides_deallocator_error(
                MLMultiArray::alloc(),
                NonNull::new_unchecked(data.as_ptr() as *mut c_void),
                &shape,
                MLMultiArrayDataType::Int32,
                &strides,
                None,
            )
            .map_err(CoreMLError::from)?;

        Ok(MultiArray { inner: multi_array })
    }

    pub fn to_featurevalue(&self) -> Retained<MLFeatureValue> {
        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        //    a. This is mitigated since we know we're creating a multi array.
        unsafe { MLFeatureValue::featureValueWithMultiArray(&self.inner) }
    }

    pub fn get_u32(&self, key: &[usize]) -> u32 {
        let key = key
            .iter()
            .map(|&x| NSNumber::new_u64(x as u64))
            .collect::<Vec<_>>();

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        //    a. TODO: This is mitigated since we check bounds before calling this method.
        unsafe {
            self.inner
                .objectForKeyedSubscript(NSArray::from_vec(key).as_ref())
                .as_u32()
        }
    }

    pub fn get_f32(&self, key: &[usize]) -> f32 {
        let key = key
            .iter()
            .map(|&x| NSNumber::new_u64(x as u64))
            .collect::<Vec<_>>();

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        //    a. TODO: This is mitigated since we check bounds before calling this method.
        unsafe {
            self.inner
                .objectForKeyedSubscript(NSArray::from_vec(key).as_ref())
                .as_f32()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_array_get_u32() {
        let multi_array = unsafe { MultiArray::from_u32_slice_1d(&[1, 2, 3]).unwrap() };
        assert_eq!(multi_array.get_u32(&[0, 0]), 1);
        assert_eq!(multi_array.get_u32(&[0, 1]), 2);
        assert_eq!(multi_array.get_u32(&[0, 2]), 3);
    }

    #[test]
    fn test_multi_array_get_f32() {
        let multi_array = unsafe { MultiArray::from_u32_slice_1d(&[1, 2, 3]).unwrap() };
        assert_eq!(multi_array.get_f32(&[0, 0]), 1.0);
        assert_eq!(multi_array.get_f32(&[0, 1]), 2.0);
        assert_eq!(multi_array.get_f32(&[0, 2]), 3.0);
    }
}
