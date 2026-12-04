#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-compressor-rs-137-16-step2-core-rule-550-c93f16c820")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_compressor_rs_137_16_step2_core_rule_543_c93f16c820() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use core::mem::MaybeUninit;

    let mut state = [vec128_storage::default(); 8];

    let mut backing = [__unsat_rerun_sym_000; 24];
    let data = backing.as_mut_ptr();

    let mach = {
        let m = MaybeUninit::<simd::x86_64::SSE2>::zeroed();
        let m = core::mem::ManuallyDrop::new(m);
        let _ = &m;
        return;
    };

    let _ = (mach, state, data);
}

