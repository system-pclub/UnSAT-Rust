#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-corety-rs-517-58-step2-core-rule-428-fa013285e2")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_corety_rs_517_58_step2_core_rule_428_fa013285e2() {
    let mut __unsat_rerun_sym_000 = 11u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 22;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 33;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 44;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 255usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 280375465082880usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let backing = vec![__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003];
    let ptr = backing.as_ptr();
    let start = __unsat_rerun_sym_004;
    let len = __unsat_rerun_sym_005;

    let v = crate::corety::U8Vec::copy_from_bytes(ptr, start, len);
    let _ = v.len();
}

