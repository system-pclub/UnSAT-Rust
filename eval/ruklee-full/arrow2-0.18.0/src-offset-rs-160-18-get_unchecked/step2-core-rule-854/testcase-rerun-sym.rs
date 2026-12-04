#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-offset-rs-160-18-get-unchecked-step2-core-rule-854-d0be98f309")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_offset_rs_160_18_get_unchecked_step2_core_rule_854_d0be98f309() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 18446744073709551614usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let offsets = crate::offset::Offsets::<i32>::new_zeroed(__unsat_rerun_sym_000);
    let _ = offsets.start_end(__unsat_rerun_sym_001);
}

