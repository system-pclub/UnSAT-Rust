#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-529-1-step2-core-rule-864-416a66a6f9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_529_1_step2_core_rule_864_416a66a6f9() {
    let mut __unsat_rerun_sym_000 = 0x1234;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing: [u16; 1] = [__unsat_rerun_sym_000];
    let s = crate::corety::U16VecSlice {
        ptr: backing.as_ptr(),
        len: 2,
    };
    let _ = s.as_slice();
}

