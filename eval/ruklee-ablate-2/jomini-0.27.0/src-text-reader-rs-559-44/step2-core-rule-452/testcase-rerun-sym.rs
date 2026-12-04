#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-559-44-step2-core-rule-452-9fb5565ac9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_559_44_step2_core_rule_452_9fb5565ac9() {
    let mut __unsat_rerun_sym_000 = 6;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data: &[u8] = b"aaaaaaaa";
    let reader = Cursor::new(&data[..]);

    let builder = crate::text::TokenReader::builder().buffer_len(__unsat_rerun_sym_000);
    let mut tr = builder.build(reader);

    let _ = tr.skip_container();
}

