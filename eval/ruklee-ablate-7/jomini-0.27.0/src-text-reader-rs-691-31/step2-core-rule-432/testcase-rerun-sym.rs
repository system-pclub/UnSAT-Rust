#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-691-31-step2-core-rule-432-d916c7b926")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_691_31_step2_core_rule_432_d916c7b926() {
    use std::io::Cursor;

    let data = b"\n\t\t\tX";
    let mut reader = crate::text::reader::TokenReader::new(Cursor::new(&data[..]));

    let _ = reader.skip_unquoted_value();
}

