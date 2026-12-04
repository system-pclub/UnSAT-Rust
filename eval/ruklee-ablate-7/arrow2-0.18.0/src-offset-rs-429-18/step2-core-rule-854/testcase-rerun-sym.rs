#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-offset-rs-429-18-step2-core-rule-854-f853719e64")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_offset_rs_429_18_step2_core_rule_854_f853719e64() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let offsets = crate::offset::OffsetsBuffer::<i32>::try_from(vec![0i32]).unwrap();
    let _ = offsets.start_end(__unsat_rerun_sym_000);
}

