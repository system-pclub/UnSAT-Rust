#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-603-18-step2-core-rule-889-60fe0f721c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_603_18_step2_core_rule_889_60fe0f721c() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 65567;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let inner = crate::unix::MmapInner::map_anon(__unsat_rerun_sym_002, __unsat_rerun_sym_003).unwrap_or_else(|_| {
        crate::unix::MmapInner::map_anon(__unsat_rerun_sym_004, __unsat_rerun_sym_005).unwrap()
    });
    let mut mmap = crate::MmapMut { inner };
    let _ = backing.as_mut_ptr();
    let _slice: &mut [u8] = std::ops::DerefMut::deref_mut(&mut mmap);
}

