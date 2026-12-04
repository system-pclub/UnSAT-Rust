#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-copyless-rs-18-13-step2-core-rule-561-19b64b8308")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_copyless_rs_18_13_step2_core_rule_561_19b64b8308() {
    let mut __unsat_rerun_sym_000 = 1u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use crate::copyless::VecHelper;

    let mut prefix = vec![(__unsat_rerun_sym_000, __unsat_rerun_sym_001)];
    let mut target: Vec<(u16, u8)> = Vec::with_capacity(__unsat_rerun_sym_002);

    let _ = prefix.alloc().init((10u16, 11u8));
    let _ = target.alloc().init((0u16, 0u8));
}

