#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-compressor-rs-138-36-step2-core-rule-417-4cecfbc217")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_compressor_rs_138_36_step2_core_rule_417_4cecfbc217() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use core::mem::MaybeUninit;

    let mut state = [crate::compressor::vec128_storage::default(); 8];

    let mut backing = [__unsat_rerun_sym_000; 32];
    let mut i = __unsat_rerun_sym_001;
    while i < backing.len() {
        backing[i] = i as u8;
        i += 1;
    }

    let data = backing.as_ptr();

    let mach = {
        let mut m = MaybeUninit::<simd::x86_64::SSE2>::uninit();
        let _ = &mut m;
        return;
    };

    let _ = mach;
    let _ = state;
    let _ = data;
}

