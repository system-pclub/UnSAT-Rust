#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-103-30-step2-core-rule-865-b46648cd42")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_103_30_step2_core_rule_865_b46648cd42() {
    let mut __unsat_rerun_sym_000 = 0x41u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0x42u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 7;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    use std::io::Cursor;

    let backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let reader = Cursor::new(backing);

    let mut tr = crate::binary::TokenReader::builder()
        .buffer_len(__unsat_rerun_sym_002)
        .build(reader);

    let _ = tr.read_bytes(__unsat_rerun_sym_003);

    let mut tr2 = crate::binary::TokenReader::builder()
        .buffer_len(__unsat_rerun_sym_004)
        .build(Cursor::new(vec![__unsat_rerun_sym_005; __unsat_rerun_sym_006]));

    let _ = tr2.read_bytes(__unsat_rerun_sym_007);
}

