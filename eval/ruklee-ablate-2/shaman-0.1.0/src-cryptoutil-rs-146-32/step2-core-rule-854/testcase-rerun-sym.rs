#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-cryptoutil-rs-146-32-step2-core-rule-854-ac6e2c105a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_cryptoutil_rs_146_32_step2_core_rule_854_ac6e2c105a() {
    let mut __unsat_rerun_sym_000 = 0u32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut dst = [__unsat_rerun_sym_000; 1];
    let input = [__unsat_rerun_sym_001; 0];
    crate::cryptoutil::read_u32v_le(&mut dst[..], &input[..]);
}

