#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-625-39-step2-core-rule-432-649da40dfe")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_625_39_step2_core_rule_432_649da40dfe() {
    use std::io::Cursor;

    let data = b"\"\\\\x\"";
    let reader = Cursor::new(&data[..]);
    let mut tr = crate::text::reader::TokenReader::new(reader);

    let _ = tr.read();
    let _ = tr.skip_unquoted_value();
}

