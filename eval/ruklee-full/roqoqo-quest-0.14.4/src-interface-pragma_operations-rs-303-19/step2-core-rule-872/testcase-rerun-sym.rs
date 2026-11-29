#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interface-pragma-operations-rs-303-19-step2-core-rule-872-dcb7fe6026")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interface_pragma_operations_rs_303_19_step2_core_rule_872_dcb7fe6026() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut qureg = Qureg::new(__unsat_rerun_sym_000, __unsat_rerun_sym_001);
    qureg.quest_env.numSeeds = __unsat_rerun_sym_002;
    qureg.quest_env.seeds = std::ptr::null_mut();

    let op = roqoqo::operations::PragmaRandomNoise::new(
        __unsat_rerun_sym_003,
        qoqo_calculator::CalculatorFloat::from(__unsat_rerun_sym_004),
        qoqo_calculator::CalculatorFloat::from(__unsat_rerun_sym_005),
        qoqo_calculator::CalculatorFloat::from(__unsat_rerun_sym_006),
    );

    let _ = execute_pragma_random_noise(&op, &mut qureg);
}

