#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-452-b3e265f444")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_452_b3e265f444() {
    let mut __unsat_rerun_sym_000 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data = b"abcd";
    let reader = Cursor::new(&data[..]);

    let mut tr = crate::text::reader::TokenReader::new(reader);

    let buf = Box::new([0u8; 3]);
    let builder = crate::text::reader::TokenReaderBuilder::default()
        .buffer(buf)
        .buffer_len(__unsat_rerun_sym_000);

    tr = builder.build(Cursor::new(&data[..]));

    let _ = tr.skip_unquoted_value();
}

