#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-cryptoutil-rs-114-32-step2-core-rule-854-e9e1aa319e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_cryptoutil_rs_114_32_step2_core_rule_854_e9e1aa319e() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut dst = [__unsat_rerun_sym_000; 1];
    let input = [__unsat_rerun_sym_001; 8];
    crate::cryptoutil::read_u64v_le(&mut dst[..], &input[..0]);
}

