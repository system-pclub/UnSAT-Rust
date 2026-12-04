#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-520-30-step2-core-rule-879-f16964595b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_520_30_step2_core_rule_879_f16964595b() {
    let mut __unsat_rerun_sym_000 = b'A';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use std::io::Cursor;

    let data = vec![__unsat_rerun_sym_000];
    let reader = Cursor::new(data);

    let mut tr = crate::text::reader::TokenReader::new(reader);

    let _ = tr.read_bytes(__unsat_rerun_sym_001);
}

