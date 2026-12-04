#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-tape-rs-520-27-from-raw-parts-step2-core-rule-880-74ca92d674")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_tape_rs_520_27_from_raw_parts_step2_core_rule_880_74ca92d674() {
    let mut __unsat_rerun_sym_000 = b'x';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = b'y';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let data = [__unsat_rerun_sym_000, __unsat_rerun_sym_001];
    let mut tape = crate::text::TextTape::default();
    let _ = crate::text::TextTapeParser::new().parse_slice_into_tape(&data[..], &mut tape);
}

