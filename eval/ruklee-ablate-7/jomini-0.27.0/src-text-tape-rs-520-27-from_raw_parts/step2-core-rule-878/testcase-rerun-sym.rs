#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-tape-rs-520-27-from-raw-parts-step2-core-rule-878-8e801579d7")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_tape_rs_520_27_from_raw_parts_step2_core_rule_878_8e801579d7() {
    let data = b" ";
    let mut tape = crate::text::TextTape::default();
    let _ = crate::text::tape::TextTapeParser::new().parse_slice_into_tape(&data[..], &mut tape);
}

