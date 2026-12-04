#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-capstone-rs-394-28-step2-core-rule-617-ac1ff7f208")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_capstone_rs_394_28_step2_core_rule_617_ac1ff7f208() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 5259407787921795968usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let buf = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let ptr = buf.as_ptr() as *mut crate::capstone_sys::cs_insn;

    let ib = crate::capstone::InstrBuf::new(
        ptr,
        __unsat_rerun_sym_002,
        __unsat_rerun_sym_003,
        crate::capstone_sys::cs_arch::CS_ARCH_X86,
    );

    let _ = ib.get(__unsat_rerun_sym_004);
}

