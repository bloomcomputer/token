use std::collections::HashMap;
use std::os::raw::c_void;
use std::ptr::NonNull;

use objc2::rc::{autoreleasepool, Retained};
use objc2::{declare_class, msg_send_id, mutability, ClassType, DeclaredClass};
use objc2_core_ml::{MLFeatureProvider, MLFeatureValue, MLMultiArray, MLMultiArrayDataType};
use objc2_foundation::{NSArray, NSNumber, NSObject, NSObjectProtocol, NSSet, NSString};

use super::CoreMLError;

unsafe fn _create_multi_array(
    data: &[Retained<NSNumber>],
    data_type: MLMultiArrayDataType,
) -> Result<Retained<MLMultiArray>, CoreMLError> {
    let shape = NSArray::<NSNumber>::from_id_slice(&[
        NSNumber::new_i64(1),
        NSNumber::new_i64(data.len() as i64),
    ]);

    let strides = NSArray::<NSNumber>::from_id_slice(&[
        NSNumber::new_u64(data.len() as u64),
        // The last stride is always 1.
        NSNumber::new_u64(1),
    ]);

    let ns_data = NSArray::<NSNumber>::from_id_slice(data);

    MLMultiArray::initWithDataPointer_shape_dataType_strides_deallocator_error(
        MLMultiArray::alloc(),
        unsafe { NonNull::new_unchecked(Retained::as_ptr(&ns_data) as *mut c_void) },
        &shape,
        data_type,
        &strides,
        None,
    )
    .map_err(|e| e.into())
}

#[derive(Clone)]
pub enum FeatureProviderValue<'a> {
    MultiArrayU32(&'a [u32]),
}

impl FeatureProviderValue<'_> {
    unsafe fn to_featurevalue_nsobject(&self) -> Result<Retained<NSObject>, CoreMLError> {
        match self {
            FeatureProviderValue::MultiArrayU32(data) => {
                // If any of the values are larger than i32, we can't convert them to NSNumber.
                if data.iter().any(|&x| x > i32::MAX as u32) {
                    return Err(CoreMLError::U32ValueTooLarge);
                }

                let ns_data = data
                    .iter()
                    .map(|&x| NSNumber::new_i32(x as i32))
                    .collect::<Vec<_>>();

                let multi_array = _create_multi_array(&ns_data, MLMultiArrayDataType::Int32)?;

                // SAFETY: This follows the rough guidance of the objc2 crate for marking
                // a method as safe.
                //
                // 1. No raw pointers.
                // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
                // 3. No known exceptions based on input.
                //    a. This is mitigated since we know we're creating a multi array.
                let feature_value =
                    unsafe { MLFeatureValue::featureValueWithMultiArray(&multi_array) };

                Ok(Retained::<MLFeatureValue>::into_super(feature_value))
            }
        }
    }
}

#[derive(Clone)]
pub struct Ivars {
    values: HashMap<&'static str, Retained<NSObject>>,
}

declare_class!(
    pub struct FeatureProvider;

    unsafe impl ClassType for FeatureProvider {
        type Super = NSObject;
        type Mutability = mutability::InteriorMutable;
        const NAME: &'static str = "FeatureProvider";
    }

    impl DeclaredClass for FeatureProvider {
        type Ivars = Ivars;
    }

    unsafe impl NSObjectProtocol for FeatureProvider {}

    unsafe impl MLFeatureProvider for FeatureProvider {
        #[method_id(featureNames)]
        #[allow(non_snake_case)]
        fn featureNames(&self) -> Retained<NSSet<NSString>> {
            let names = self.ivars().values.keys().map(|s| NSString::from_str(s)).collect::<Vec<_>>();
            NSSet::from_id_slice(&names)
        }

        #[method_id(featureValueForName:)]
        #[allow(non_snake_case)]
        fn featureValueForName(&self, feature_name: &NSString) -> Option<Retained<NSObject>> {
            let mut ret_value: Option<Retained<NSObject>> = None;
            autoreleasepool(|pool| {
                let feature_name = feature_name.as_str(pool);
                ret_value = self.ivars().values.get(&feature_name).cloned()
            });

            ret_value
        }
    }
);

impl FeatureProvider {
    pub unsafe fn new(
        precomp_values: HashMap<&'static str, FeatureProviderValue>,
    ) -> Result<Retained<Self>, CoreMLError> {
        let mut ivars = Ivars {
            values: HashMap::new(),
        };

        for (name, value) in precomp_values {
            let ns_value = value.to_featurevalue_nsobject()?;
            ivars.values.insert(name, ns_value);
        }

        let this = Self::alloc().set_ivars(ivars);
        Ok(unsafe { msg_send_id![super(this), init] })
    }
}
