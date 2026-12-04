#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-629-39-step2-core-rule-432-707d8096f2")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_629_39_step2_core_rule_432_707d8096f2() {
    use std::io::Cursor;

    let data = b"\"\"";
    let reader = Cursor::new(&data[..]);
    let mut tr = crate::text::reader::TokenReader::new(reader);

    let _ = tr.read();
    let _ = tr.skip_container();
}

