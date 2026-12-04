#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-559-44-step2-core-rule-452-e592f774cd")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_559_44_step2_core_rule_445_e592f774cd() {
    let data: &'static [u8] = b"aaaaaaaa";
    let mut reader = crate::text::reader::TokenReader::from_slice(data);

    let buf = crate::buffer::BufferWindow::from_slice(data);
    reader.buf = buf;

    let _ = reader.skip_container();
}

