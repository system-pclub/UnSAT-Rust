#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-545-1-step2-core-rule-864-d69bd9de19")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_545_1_step2_core_rule_864_d69bd9de19() {
    let mut __unsat_rerun_sym_000 = 0x1122_3344;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing: [u32; 1] = [__unsat_rerun_sym_000];
    let receiver = crate::corety::U32VecSlice {
        ptr: backing.as_ptr(),
        len: 2,
    };
    let _ = receiver.as_slice();
}

