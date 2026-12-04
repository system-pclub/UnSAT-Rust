#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-751-24-add-482-35-step2-core-rule-432-12d90f7fdf")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_751_24_add_482_35_step2_core_rule_432_12d90f7fdf() {
    use std::io::Cursor;

    let data = b"\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"";
    let mut reader = crate::text::reader::TokenReader::new(Cursor::new(&data[..]));

    let _ = reader.read();
}

