#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-capstone-rs-394-28-step2-core-rule-617-ac1ff7f208")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_capstone_rs_394_28_step2_core_rule_617_ac1ff7f208() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 138554950811648usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let backing = vec![std::mem::MaybeUninit::<crate::capstone_sys::cs_insn>::uninit(); 1];
    let ptr = backing.as_ptr() as *mut crate::capstone_sys::cs_insn;

    let buf = crate::capstone::InstrBuf::new(
        ptr,
        __unsat_rerun_sym_000,
        __unsat_rerun_sym_001,
        crate::capstone_sys::cs_arch::CS_ARCH_X86,
    );

    let _ = buf.get(__unsat_rerun_sym_002);
}

