#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-capstone-rs-394-28-step2-core-rule-616-68639d0228")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_capstone_rs_394_28_step2_core_rule_616_68639d0228() {
    let mut __unsat_rerun_sym_000 = 12_190_935_320_589_219_839usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 12_190_935_320_589_219_839usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut insn = std::mem::MaybeUninit::<crate::capstone_sys::cs_insn>::zeroed();
    let ptr = insn.as_mut_ptr();

    let buf = crate::capstone::InstrBuf::new(
        ptr,
        __unsat_rerun_sym_000,
        __unsat_rerun_sym_001,
        crate::capstone_sys::cs_arch::CS_ARCH_X86,
    );

    let _ = buf.get(__unsat_rerun_sym_002);
}

