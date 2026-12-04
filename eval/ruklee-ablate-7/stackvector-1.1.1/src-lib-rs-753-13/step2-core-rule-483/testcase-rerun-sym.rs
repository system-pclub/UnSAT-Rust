#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-753-13-step2-core-rule-483-d05dc47039")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_753_13_step2_core_rule_483_d05dc47039() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    type A = [(u16, u8); 1];

    let mut v: StackVec<A> = StackVec::new();
    v.length = __unsat_rerun_sym_000;
    let s: &[(u16, u8)] = &[];

    v.insert_from_slice(__unsat_rerun_sym_001, s);
}

