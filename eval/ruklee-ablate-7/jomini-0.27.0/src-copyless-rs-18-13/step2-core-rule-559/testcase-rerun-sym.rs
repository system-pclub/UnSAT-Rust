#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-copyless-rs-18-13-step2-core-rule-559-5a3e99041b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_copyless_rs_18_13_step2_core_rule_559_5a3e99041b() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x1f2e_3d4c_5b6a_7988u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use crate::copyless::VecHelper;

    let mut backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let alloc = backing.alloc();

    let _ = alloc.init(__unsat_rerun_sym_002);
}

