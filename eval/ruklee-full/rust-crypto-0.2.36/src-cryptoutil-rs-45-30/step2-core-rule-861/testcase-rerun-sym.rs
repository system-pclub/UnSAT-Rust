#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-cryptoutil-rs-45-30-step2-core-rule-861-20eaebc2ef")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_cryptoutil_rs_45_30_step2_supplement_7_20eaebc2ef() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut dst = [__unsat_rerun_sym_000; 1];
    let input = [__unsat_rerun_sym_001; 0];
    crate::cryptoutil::write_u64v_le(&mut dst[..], &input[..]);
}

