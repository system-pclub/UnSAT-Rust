#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-iterator-rs-36-24-step2-core-rule-854-596b08296d")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_iterator_rs_36_24_step2_core_rule_854_596b08296d() {
    let values: crate::buffer::Buffer<crate::types::simd::f16x32> = Vec::<crate::types::simd::f16x32>::new().into();
    let mut it = crate::buffer::iterator::IntoIter::new(values);
    let _ = it.next();
}

