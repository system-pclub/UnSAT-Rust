#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-753-13-step2-core-rule-482-ac838baeec")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_753_13_step2_core_rule_482_ac838baeec() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    type A = [(u16, u8); 1];

    let mut v: StackVec<A> = StackVec::from_buf_and_len([(0u16, 0u8)], __unsat_rerun_sym_000);

    let backing = [(__unsat_rerun_sym_001, __unsat_rerun_sym_002); 1];
    let slice: &[(u16, u8)] = &backing[..];

    v.insert_from_slice(__unsat_rerun_sym_003, slice);
}

