use std::collections::HashMap;

use objc2::rc::{autoreleasepool, Retained};
use objc2::{declare_class, msg_send_id, mutability, ClassType, DeclaredClass};
use objc2_core_ml::{MLFeatureProvider, MLFeatureValue};
use objc2_foundation::{NSObject, NSObjectProtocol, NSSet, NSString};

use super::{CoreMLError, MultiArray};

#[derive(Clone)]
pub enum FeatureProviderValue<'a> {
    MultiArrayU32(&'a [u32]),
}

impl FeatureProviderValue<'_> {
    unsafe fn to_featurevalue_nsobject(&self) -> Result<Retained<NSObject>, CoreMLError> {
        match self {
            FeatureProviderValue::MultiArrayU32(data) => {
                let multi_array = MultiArray::from_u32_slice_1d(data)?;
                Ok(Retained::<MLFeatureValue>::into_super(
                    multi_array.to_featurevalue(),
                ))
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
