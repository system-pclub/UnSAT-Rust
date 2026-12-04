#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-453-d681cc3d7c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_453_d681cc3d7c() {
    let mut __unsat_rerun_sym_000 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data = b"abcd";
    let mut reader = crate::text::reader::TokenReader::new(Cursor::new(&data[..]));

    let buf = crate::buffer::BufferWindowBuilder::default()
        .buffer_len(__unsat_rerun_sym_000)
        .build();

    reader.buf = buf;
    reader.buf.start = reader.buf.buf.as_ptr();
    reader.buf.end = reader.buf.buf.as_ptr().wrapping_add(4);

    let _ = reader.skip_unquoted_value();
}

