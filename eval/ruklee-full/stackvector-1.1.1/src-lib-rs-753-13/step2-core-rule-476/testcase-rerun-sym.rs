#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-753-13-step2-core-rule-476-b64d850aac")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_753_13_step2_core_rule_476_b64d850aac() {
    let mut __unsat_rerun_sym_000 = 18446744073709543424usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut v: StackVec<[u8; 8]> = StackVec::new();
    v.length = __unsat_rerun_sym_000;
    let src: [u8; 1] = [__unsat_rerun_sym_001];
    v.insert_from_slice(__unsat_rerun_sym_002, &src);
}

