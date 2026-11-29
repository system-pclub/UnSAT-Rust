#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-capstone-rs-394-28-step2-core-rule-617-ac1ff7f208")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_capstone_rs_394_28_step2_core_rule_617_ac1ff7f208() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 5250953393370954080usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use crate::capstone as cs;

    let mut backing = vec![std::mem::MaybeUninit::<cs::cs_insn>::uninit(); 1];
    let ptr = backing.as_mut_ptr() as *mut cs::cs_insn;

    let buf = cs::InstrBuf::new(ptr, __unsat_rerun_sym_000, __unsat_rerun_sym_001, cs::cs_arch::CS_ARCH_X86);

    let _ = buf.get(__unsat_rerun_sym_002);
}

