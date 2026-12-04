#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-compressor-rs-138-16-step2-core-rule-548-bad7877e52")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_compressor_rs_138_16_step2_core_rule_541_bad7877e52() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use core::mem::MaybeUninit;

    let mut state = [MaybeUninit::<vec128_storage>::uninit(); 8];
    let state_ptr = state.as_mut_ptr() as *mut [vec128_storage; 8];

    let mut data = [__unsat_rerun_sym_000; 32];
    let data_ptr = data.as_ptr();

    let _ = state_ptr;
    let _ = data_ptr;
}

