#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-offset-rs-149-30-step2-core-rule-232-d4fa49a0ea")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_offset_rs_149_30_step2_core_rule_232_d4fa49a0ea() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let offsets = crate::offset::Offsets::<i32>::new_zeroed(__unsat_rerun_sym_000);
    let _ = offsets.last();
}

