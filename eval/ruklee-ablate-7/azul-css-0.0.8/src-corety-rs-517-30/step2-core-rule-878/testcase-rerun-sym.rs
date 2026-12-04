#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-corety-rs-517-30-step2-core-rule-878-cdeb6019bc")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_corety_rs_517_30_step2_core_rule_878_cdeb6019bc() {
    let mut __unsat_rerun_sym_000 = 11u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 255usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 255usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let backing = [__unsat_rerun_sym_000; 256];
    let ptr = backing.as_ptr();
    let start = __unsat_rerun_sym_001;
    let len = __unsat_rerun_sym_002;
    let _ = crate::corety::U8Vec::copy_from_bytes(ptr, start, len);
}

