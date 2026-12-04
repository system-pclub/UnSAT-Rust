#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-452-b3e265f444")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_452_b3e265f444() {
    use std::io::Cursor;

    let data: &[u8] = b"";
    let mut reader = crate::text::reader::TokenReader::new(Cursor::new(data));

    let _ = reader.skip_unquoted_value();
}

