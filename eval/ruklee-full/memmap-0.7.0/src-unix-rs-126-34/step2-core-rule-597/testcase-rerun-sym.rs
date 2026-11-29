#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-unix-rs-126-34-step2-core-rule-597-69ae8cce28")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_unix_rs_126_34_step2_core_rule_597_69ae8cce28() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 9223372036854773945usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let file = File::open("/dev/zero").unwrap();
    let mut mm = crate::unix::MmapInner::map(__unsat_rerun_sym_000, &file, __unsat_rerun_sym_001).unwrap();
    let _ = mm.flush(__unsat_rerun_sym_002, __unsat_rerun_sym_003);
}

