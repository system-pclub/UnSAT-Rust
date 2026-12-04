#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-550-24-step2-core-rule-541-17c332b39c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_550_24_step2_core_rule_534_17c332b39c() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 2081785348801469684usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut v: StackVec<[u8; 1]> = StackVec::from_buf_and_len([7u8; 1], __unsat_rerun_sym_000);
    v.length = __unsat_rerun_sym_001;
    let _ = v.remove(__unsat_rerun_sym_002);
}

