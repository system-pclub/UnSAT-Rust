#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-offset-rs-160-18-step2-core-rule-854-8e1d995ed3")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_offset_rs_160_18_step2_core_rule_854_8e1d995ed3() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let offsets = crate::offset::Offsets::<i32>::new_zeroed(__unsat_rerun_sym_000);
    let _ = offsets.start_end(__unsat_rerun_sym_001);
}

