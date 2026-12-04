#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-tape-rs-623-36-from-raw-parts-step2-core-rule-885-23b750e7ca")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_tape_rs_623_36_from_raw_parts_step2_core_rule_885_23b750e7ca() {
    let data = b"[x";
    let mut tape = crate::text::TextTape::default();
    let parser = crate::text::tape::TextTapeParser::new();
    let _ = parser.parse_slice_into_tape(data, &mut tape);
}

