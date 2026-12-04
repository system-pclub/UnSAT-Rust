#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-offset-rs-418-30-step2-core-rule-232-86edf3adf8")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_offset_rs_418_30_step2_core_rule_232_86edf3adf8() {
    let buf: crate::buffer::Buffer<i32> = Vec::<i32>::new().into();
    let offsets = crate::offset::OffsetsBuffer::try_from(buf).unwrap();
    let _ = offsets.last();
}

