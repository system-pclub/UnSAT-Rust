#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-453-d681cc3d7c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_453_d681cc3d7c() {
    let data = b"rgb";
    let mut reader = crate::text::TokenReader::new(&data[..]);
    let _ = reader.skip_unquoted_value();
}

