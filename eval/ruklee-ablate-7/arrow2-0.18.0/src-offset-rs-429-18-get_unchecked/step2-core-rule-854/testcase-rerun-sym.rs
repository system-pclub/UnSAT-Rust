#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-offset-rs-429-18-get-unchecked-step2-core-rule-854-655dd87620")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_offset_rs_429_18_get_unchecked_step2_core_rule_854_655dd87620() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let offsets = crate::offset::OffsetsBuffer::<i32>::try_from(vec![0i32]).unwrap();
    let _ = offsets.start_end(usize::MAX - __unsat_rerun_sym_000);
}

