#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-tape-rs-623-36-from-raw-parts-step2-core-rule-879-c97169cc33")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_tape_rs_623_36_from_raw_parts_step2_core_rule_879_c97169cc33() {
    let mut __unsat_rerun_sym_000 = b'[';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = b'x';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = b']';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let data = [__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002];
    let mut tape = crate::TextTape::default();
    let _ = crate::text::tape::TextTapeParser::new().parse_slice_into_tape(&data, &mut tape);
}

