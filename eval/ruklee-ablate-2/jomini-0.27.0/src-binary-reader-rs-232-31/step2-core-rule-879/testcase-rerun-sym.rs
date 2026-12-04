#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-232-31-step2-core-rule-879-73cfa418f9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_232_31_step2_core_rule_879_73cfa418f9() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::binary::reader::TokenReaderBuilder;

    let backing = vec![0x2d, 0x28, 0x01, 0x00].into_boxed_slice();
    let reader = std::io::Cursor::new(&backing[..]);

    let mut tr = TokenReaderBuilder::default()
        .buffer_len(__unsat_rerun_sym_000)
        .build(reader);

    let _ = tr.next();
}

