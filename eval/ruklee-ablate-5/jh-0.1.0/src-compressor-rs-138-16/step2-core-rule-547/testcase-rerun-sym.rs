#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-compressor-rs-138-16-step2-core-rule-547-b72e2498c8")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_compressor_rs_138_16_step2_core_rule_540_b72e2498c8() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u128;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let state = [__unsat_rerun_sym_000; 128];
    let mut words = [__unsat_rerun_sym_001; 4];
    let data = words.as_mut_ptr() as *const u8;
    let _ = state;
    let _ = data;
    let _ = words;
}

