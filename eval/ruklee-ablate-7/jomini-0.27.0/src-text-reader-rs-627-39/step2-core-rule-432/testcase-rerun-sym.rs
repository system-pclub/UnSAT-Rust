#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-627-39-step2-core-rule-432-baa8089b77")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_627_39_step2_core_rule_432_baa8089b77() {
    use std::io::Cursor;

    let data = b"\"a\"";
    let reader = Cursor::new(&data[..]);
    let mut tr = crate::text::reader::TokenReader::new(reader);

    let _ = tr.read();
    let _ = tr.skip_container();
}

