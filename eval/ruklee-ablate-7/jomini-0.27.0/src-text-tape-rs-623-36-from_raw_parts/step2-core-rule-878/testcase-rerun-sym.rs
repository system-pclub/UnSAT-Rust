#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-tape-rs-623-36-from-raw-parts-step2-core-rule-878-8ab74fdf8c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_tape_rs_623_36_from_raw_parts_step2_core_rule_878_8ab74fdf8c() {
    let data = b"[";
    let mut tape = crate::TextTape::default();
    let _ = crate::text::tape::TextTapeParser::new().parse_slice_into_tape(data, &mut tape);
}

