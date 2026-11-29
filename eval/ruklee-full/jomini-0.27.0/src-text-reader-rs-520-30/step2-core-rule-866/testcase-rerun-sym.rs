#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-520-30-step2-core-rule-866-07078528ec")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_520_30_step2_core_rule_866_07078528ec() {
    let mut __unsat_rerun_sym_000 = b'A';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 9;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use std::io::Cursor;

    let backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let reader = Cursor::new(backing);

    let mut tr = crate::text::reader::TokenReader::new(reader);

    let _ = tr.read_bytes(__unsat_rerun_sym_002);
}

