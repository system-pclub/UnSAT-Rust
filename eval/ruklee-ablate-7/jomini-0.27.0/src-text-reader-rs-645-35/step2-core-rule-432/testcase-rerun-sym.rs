#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-645-35-step2-core-rule-432-dda5ea4443")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_645_35_step2_core_rule_432_dda5ea4443() {
    use std::io::Cursor;

    let data = b"#aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let reader = Cursor::new(&data[..]);
    let mut tr = crate::text::reader::TokenReader::new(reader);

    let _ = tr.skip_unquoted_value();
}

