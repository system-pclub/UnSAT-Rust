#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-common-rs-78-18-step2-core-rule-428-875ff10c15")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_common_rs_78_18_step2_core_rule_428_875ff10c15() {
    let mut __unsat_rerun_sym_000 = b'0';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let backing = [__unsat_rerun_sym_000; 8];
    let mut s = crate::common::AsciiStr::new(&backing);

    let _ = s.step_by(__unsat_rerun_sym_001);

    let tiny = [__unsat_rerun_sym_002; 1];
    let mut t = crate::common::AsciiStr::new(&tiny);

    let _ = t.step_by(__unsat_rerun_sym_003);

    let _ = t.check_len(usize::MAX);
}

