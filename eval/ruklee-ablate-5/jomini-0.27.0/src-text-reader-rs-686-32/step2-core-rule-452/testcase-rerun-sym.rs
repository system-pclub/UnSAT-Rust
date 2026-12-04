#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-452-9a3b5e856e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_445_9a3b5e856e() {
    use std::io::Cursor;

    let data = b"abc";
    let reader = Cursor::new(&data[..]);

    let mut tr = crate::text::reader::TokenReader::new(reader);
    let _ = tr.skip_unquoted_value();
}

