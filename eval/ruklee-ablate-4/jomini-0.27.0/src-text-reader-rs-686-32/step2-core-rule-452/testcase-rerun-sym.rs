#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-452-9a3b5e856e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_445_9a3b5e856e() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data = b"abcd";
    let mut reader = crate::text::reader::TokenReader::new(Cursor::new(&data[..]));

    let buf = crate::buffer::BufferWindowBuilder::default()
        .buffer_len(__unsat_rerun_sym_000)
        .build();

    reader.buf = buf;
    let _ = reader.skip_unquoted_value();
}

