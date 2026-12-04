#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-686-32-step2-core-rule-452-b3e265f444")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_686_32_step2_core_rule_452_b3e265f444() {
    let mut __unsat_rerun_sym_000 = b'a';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = b'b';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = b'c';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    use std::io::Cursor;

    let data = [__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002];
    let reader = Cursor::new(&data[..]);

    let mut tr = crate::text::reader::TokenReader::new(reader);
    let _ = tr.read_bytes(__unsat_rerun_sym_003);
    let _ = tr.skip_unquoted_value();
}

