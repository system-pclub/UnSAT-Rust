#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-file-core-api-3a5fcad57c24b2751b8427aa-rule-007-36058fb832")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_file_core_api_3a5fcad57c24b2751b8427aa_rule_007_36058fb832() {
    let mut __unsat_rerun_sym_000 = 869;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 619;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 13835058055282163947usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 4611686018427387904usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut stack = crate::Stack::new();

    let data = stack.data_mut();
    data.reserve_exact(__unsat_rerun_sym_000 - data.capacity());
    data.resize(__unsat_rerun_sym_001, crate::primitives::U256::ZERO);

    let _ = stack.exchange(__unsat_rerun_sym_002, __unsat_rerun_sym_003);
}

