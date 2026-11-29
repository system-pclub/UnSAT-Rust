#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-232-31-step2-core-rule-866-137b5648b4")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_232_31_step2_core_rule_866_137b5648b4() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let backing = [__unsat_rerun_sym_000; 1];
    let reader = &backing[..];

    let mut tr = crate::binary::TokenReader::builder()
        .buffer_len(usize::MAX - __unsat_rerun_sym_001)
        .build(reader);

    let _ = tr.next();
}

