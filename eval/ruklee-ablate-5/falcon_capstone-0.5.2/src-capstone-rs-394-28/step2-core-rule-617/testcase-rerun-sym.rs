#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-capstone-rs-394-28-step2-core-rule-617-8320fceb96")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_capstone_rs_394_28_step2_core_rule_610_8320fceb96() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 10539881998049375309usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let backing = [crate::capstone_sys::cs_insn {
        id: __unsat_rerun_sym_000,
        address: __unsat_rerun_sym_001,
        size: __unsat_rerun_sym_002,
        bytes: [__unsat_rerun_sym_003; 16],
        mnemonic: [__unsat_rerun_sym_004; 32],
        op_str: [__unsat_rerun_sym_005; 160],
        detail: std::ptr::null_mut(),
    }];

    let buf = crate::capstone::InstrBuf::new(
        backing.as_ptr() as *mut crate::capstone_sys::cs_insn,
        __unsat_rerun_sym_006,
        __unsat_rerun_sym_007,
        crate::capstone_sys::cs_arch::CS_ARCH_X86,
    );

    let _ = buf.get(__unsat_rerun_sym_008);
}

