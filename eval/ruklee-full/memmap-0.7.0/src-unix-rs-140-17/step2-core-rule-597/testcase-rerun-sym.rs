#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-unix-rs-140-17-step2-core-rule-597-3a34b16179")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_unix_rs_140_17_step2_core_rule_597_3a34b16179() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 36028797018963985usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let f = File::open("/dev/zero").unwrap();
    let mut m = crate::unix::MmapInner::map(__unsat_rerun_sym_000, &f, __unsat_rerun_sym_001).unwrap();
    let _ = m.flush_async(__unsat_rerun_sym_002, __unsat_rerun_sym_003);
}

