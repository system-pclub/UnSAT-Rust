#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-copyless-rs-18-29-step2-core-rule-618-dab1dbe804")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_copyless_rs_18_29_step2_core_rule_618_dab1dbe804() {
    let mut __unsat_rerun_sym_000 = 0u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut prefix = vec![(__unsat_rerun_sym_000, __unsat_rerun_sym_001); 1];
    let mut target = Vec::<(u16, u8)>::with_capacity(0);

    let prefix_alloc = crate::copyless::VecHelper::alloc(&mut prefix);
    let _ = prefix_alloc.init((1u16, 2u8));

    let target_alloc = crate::copyless::VecHelper::alloc(&mut target);
    let _ = target_alloc.init((3u16, 4u8));
}

