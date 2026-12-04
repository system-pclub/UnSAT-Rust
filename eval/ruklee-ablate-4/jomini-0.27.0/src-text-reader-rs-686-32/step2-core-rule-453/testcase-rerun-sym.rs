#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-453-5128c2e99b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_446_5128c2e99b() {
    let data: &[u8] = b"abcd";
    let mut reader = crate::text::reader::TokenReader::from_slice(data);

    let _ = reader.skip_unquoted_value();
}

