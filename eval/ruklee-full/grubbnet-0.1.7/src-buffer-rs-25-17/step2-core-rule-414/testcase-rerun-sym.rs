#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-25-17-step2-core-rule-414-863166b9d8")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_25_17_step2_core_rule_414_863166b9d8() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0xAA;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0xBB;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0xCC;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut buf = crate::buffer::NetworkBuffer::new();

    buf.data[__unsat_rerun_sym_000] = __unsat_rerun_sym_001;
    buf.data[__unsat_rerun_sym_002] = __unsat_rerun_sym_003;
    buf.data[__unsat_rerun_sym_004] = __unsat_rerun_sym_005;

    buf.offset = __unsat_rerun_sym_006;

    buf.drain(__unsat_rerun_sym_007);
}

