// Check whether the exported Option<&u32> uses a single nullable pointer.
include!("../support/mod.rs");

#[cfg_attr(feature = "uniffi", uniffi::export)]
#[cfg_attr(feature = "boltffi", boltffi::export)]
#[cfg_attr(feature = "interoptopus", interoptopus::ffi)]
#[cfg_attr(feature = "safer_ffi", safer_ffi::ffi_export)]
pub fn read_optional(input: Option<&u32>) -> u32 {
    input.copied().unwrap_or(u32::MAX)
}

#[cfg(feature = "diplomat")]
#[diplomat::bridge]
pub mod diplomat_case {
    pub fn read_optional(input: Option<&u32>) -> u32 {
        super::read_optional(input)
    }
}

#[cfg(feature = "co3")]
co3::ffi! {
    #![unsafe(export("C"))]

    fn read_optional(input: Option<&u32>) -> u32;
}

#[cfg(any(feature = "uniffi", feature = "boltffi"))]
fn main() {}

#[cfg(any(
    feature = "co3",
    feature = "diplomat",
    feature = "interoptopus",
    feature = "safer_ffi"
))]
fn main() {
    #[cfg(feature = "co3")]
    type AbiArgument = <Option<&'static u32> as co3::ReprC>::CType;
    #[cfg(feature = "safer_ffi")]
    type AbiArgument = <Option<&'static u32> as safer_ffi::layout::ReprC>::CLayout;
    #[cfg(any(feature = "diplomat", feature = "interoptopus"))]
    type AbiArgument = Option<&'static u32>;

    const {
        assert!(size_of::<AbiArgument>() == size_of::<*const u32>());
        assert!(align_of::<AbiArgument>() == align_of::<*const u32>());
    }

    unsafe extern "C" {
        #[cfg_attr(feature = "co3", link_name = "optional_reference__read_optional")]
        #[cfg_attr(feature = "diplomat", link_name = "diplomat_external_read_optional")]
        #[cfg_attr(
            any(feature = "interoptopus", feature = "safer_ffi"),
            link_name = "read_optional"
        )]
        fn exported_read_optional(input: *const u32) -> u32;
    }

    // Null encodes None. Each non-null pointer borrows a live u32 for the call.
    unsafe {
        assert_eq!(exported_read_optional(core::ptr::null()), u32::MAX);
        for value in [0, 42] {
            assert_eq!(exported_read_optional(&value), value);
        }
    }
}
