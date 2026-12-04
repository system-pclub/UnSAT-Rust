#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-232-31-step2-core-rule-880-c256bb2232")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_232_31_step2_core_rule_861_c256bb2232() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use std::io::Cursor;

    let backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001].into_boxed_slice();
    let reader = Cursor::new(&b""[..]);

    let mut tr = crate::binary::TokenReader::builder()
        .buffer(backing)
        .build(reader);

    let _ = tr.next();
}

