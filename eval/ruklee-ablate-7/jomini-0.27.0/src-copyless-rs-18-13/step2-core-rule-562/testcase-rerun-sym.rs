#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-copyless-rs-18-13-step2-core-rule-562-52f96ea53a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_copyless_rs_18_13_step2_core_rule_562_52f96ea53a() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x3132333435363738u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use crate::copyless::VecHelper;

    let mut backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let mut v: Vec<u64> = Vec::new();

    let alloc = <Vec<u64> as VecHelper<u64>>::alloc(&mut v);
    let _ = alloc.init(__unsat_rerun_sym_002);

    let _ = backing.len();
}

