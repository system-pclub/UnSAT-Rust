#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-453-5128c2e99b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_446_5128c2e99b() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data: &'static [u8] = b"abcd";
    let reader = Cursor::new(data);

    let mut tr = crate::text::reader::TokenReader::new(reader);

    let buf = vec![0u8; 4].into_boxed_slice();
    let builder = crate::text::reader::TokenReaderBuilder::default()
        .buffer(buf)
        .buffer_len(__unsat_rerun_sym_000);
    tr = builder.build(Cursor::new(data));

    let _ = tr.skip_unquoted_value();
}

