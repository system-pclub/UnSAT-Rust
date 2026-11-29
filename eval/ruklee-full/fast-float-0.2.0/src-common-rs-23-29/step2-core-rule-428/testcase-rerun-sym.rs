#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-common-rs-23-29-step2-core-rule-428-72ec58c44b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_common_rs_23_29_step2_core_rule_428_72ec58c44b() {
    let mut __unsat_rerun_sym_000 = b'0';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 32768;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = b'1';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let backing = [__unsat_rerun_sym_000; 1];
    let mut s = crate::common::AsciiStr::new(&backing);

    let _ = s.step_by(__unsat_rerun_sym_001);

    let tiny = [__unsat_rerun_sym_002; 1];
    let mut t = crate::common::AsciiStr::new(&tiny);
    let _ = t.step_by(__unsat_rerun_sym_003);
}

