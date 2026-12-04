#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-232-31-step2-core-rule-880-c256bb2232")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_232_31_step2_core_rule_861_c256bb2232() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [__unsat_rerun_sym_000; 1];
    let reader = std::io::Cursor::new(&backing[..]);

    let builder = crate::binary::TokenReader::builder().buffer_len(usize::MAX);
    let mut tr = builder.build(reader);

    let _ = tr.next();
}

