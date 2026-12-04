#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-tape-rs-623-36-from-raw-parts-step2-core-rule-880-46f527ffaf")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_tape_rs_623_36_from_raw_parts_step2_core_rule_880_46f527ffaf() {
    let mut __unsat_rerun_sym_000 = b'[';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = b'x';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let data = [__unsat_rerun_sym_000, __unsat_rerun_sym_001];
    let mut tape = crate::text::TextTape::default();
    let _ = crate::text::TextTapeParser::new().parse_slice_into_tape(&data, &mut tape);
}

