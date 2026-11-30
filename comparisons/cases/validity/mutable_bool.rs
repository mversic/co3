// Mutable bool exports and foreign writes to non-robust storage.
include!("../support/mod.rs");

#[cfg_attr(feature = "uniffi", uniffi::export)]
#[cfg_attr(feature = "boltffi", boltffi::export)]
#[cfg_attr(feature = "interoptopus", interoptopus::ffi)]
#[cfg_attr(feature = "safer_ffi", safer_ffi::ffi_export)]
pub fn update(input: &mut bool) {
    *input = true;
}

#[cfg(feature = "diplomat")]
#[diplomat::bridge]
pub mod diplomat_case {
    pub fn update(input: &mut bool) {
        *input = true;
    }
}

#[cfg(feature = "co3")]
co3::ffi! {
    #![unsafe(export("C"))]

    fn update(#[soft] input: &mut bool);
}

// Exercise the other call direction with a byte-addressable ABI temporary.
#[cfg(any(feature = "co3", feature = "interoptopus", feature = "safer_ffi"))]
#[unsafe(export_name = "comparison_write_bool")]
unsafe extern "C" fn write_byte(output: *mut u8, byte: u8) -> u8 {
    unsafe { output.write(byte) };
    0
}

#[cfg(feature = "co3")]
fn check_writeback(mut call: impl FnMut(&mut bool, u8) -> u8) {
    for (byte, expected, final_value) in
        [(0u8, Some(0u8), false), (1, Some(0), true), (2, None, true)]
    {
        let mut value = true;
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| call(&mut value, byte)));
        assert_eq!(result.ok(), expected);
        assert_eq!(value, final_value);
    }
}

#[cfg(feature = "co3")]
fn main() {
    co3::ffi! {
        #![unsafe(extern("C"))]

        #[symbol_name = "mutable_bool__update"]
        fn imported_update(input: &mut u8);

        #[symbol_name = "comparison_write_bool"]
        fn write_bool(#[soft] output: &mut bool, byte: u8) -> u8;
    }

    validate(imported_update);
    check_writeback(write_bool);
}

#[cfg(feature = "uniffi")]
fn main() {}

#[cfg(feature = "boltffi")]
fn main() {
    // BoltFFI passes this scalar by value, leaving caller storage unchanged.
    let value = false;
    let status = unsafe { boltffi_function_12mutable_bool6update(value) };
    assert!(status.is_ok());
    assert!(!value);
}

#[cfg(feature = "diplomat")]
fn main() {
    unsafe extern "C" {
        #[link_name = "diplomat_external_update"]
        fn exported_update(input: *mut u8);
    }
    validate(|byte| unsafe { exported_update(byte) });
}

#[cfg(any(feature = "interoptopus", feature = "safer_ffi"))]
fn main() {
    unsafe extern "C" {
        #[link_name = "update"]
        fn exported_update(input: *mut u8);
    }
    validate(|byte| unsafe { exported_update(byte) });
    unsafe extern "C" {
        #[link_name = "invalidate_bool"]
        fn exported_invalidate_bool(input: *mut u8);
    }
    let mut storage = 1u8;
    // Deliberately invalidate the input bool while its mutable borrow is live.
    // Native execution only observes missing rejection; this is intentional UB,
    // not evidence that the operation is sound or has defined behavior.
    unsafe { exported_invalidate_bool(&mut storage) };
    assert_eq!(storage, 2);
}

#[cfg(any(feature = "interoptopus", feature = "safer_ffi"))]
#[cfg_attr(feature = "interoptopus", interoptopus::ffi)]
#[cfg_attr(feature = "safer_ffi", safer_ffi::ffi_export)]
pub fn invalidate_bool(input: &mut bool) {
    unsafe extern "C" {
        #[link_name = "comparison_write_bool"]
        fn foreign_write(output: *mut u8, byte: u8) -> u8;
    }
    // Intentionally violate bool validity through the INPUT argument.
    unsafe { foreign_write(core::ptr::from_mut(input).cast(), 2) };
}

fn validate(call: impl FnOnce(&mut u8)) {
    let mut byte = 0u8;
    // The caller supplies exclusively borrowed storage containing a valid bool.
    call(&mut byte);
    assert_eq!(byte, 1);
}
