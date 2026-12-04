#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-cryptoutil-rs-130-32-step2-core-rule-854-24d741e970")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_cryptoutil_rs_130_32_step2_core_rule_854_24d741e970() {
    let mut __unsat_rerun_sym_000 = 0u32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut dst = [__unsat_rerun_sym_000; 1];
    let input: &[u8] = &[];
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::cryptoutil::read_u32v_be(&mut dst[..], input);
    }));
}

