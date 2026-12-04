#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-compressor-rs-114-16-step2-core-rule-547-1e7246eac8")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_compressor_rs_114_16_step2_core_rule_540_1e7246eac8() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use core::mem::MaybeUninit;

    let state = [simd::vec128_storage::default(); 8];

    let mut backing = [__unsat_rerun_sym_000; 64];
    let data = backing.as_ptr();

    let mut out = MaybeUninit::<[simd::vec128_storage; 8]>::uninit();

    let _ = out.as_mut_ptr();

    let _ = state;
    let _ = data;
    let _ = out;
}

