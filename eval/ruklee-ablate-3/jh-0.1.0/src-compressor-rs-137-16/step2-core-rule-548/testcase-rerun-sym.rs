#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-compressor-rs-137-16-step2-core-rule-548-03808acfb7")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_compressor_rs_137_16_step2_core_rule_548_03808acfb7() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 5;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 6;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 7;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut __unsat_rerun_sym_014 = 24;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_014, "__unsat_rerun_sym_014");
    let mut __unsat_rerun_sym_015 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_015, "__unsat_rerun_sym_015");
    let mut __unsat_rerun_sym_016 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_016, "__unsat_rerun_sym_016");
    let mut __unsat_rerun_sym_017 = 128;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_017, "__unsat_rerun_sym_017");
    let mut __unsat_rerun_sym_018 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_018, "__unsat_rerun_sym_018");
    let mut __unsat_rerun_sym_019 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_019, "__unsat_rerun_sym_019");
    let mut __unsat_rerun_sym_020 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_020, "__unsat_rerun_sym_020");
    let mut __unsat_rerun_sym_021 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_021, "__unsat_rerun_sym_021");
    let mut __unsat_rerun_sym_022 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_022, "__unsat_rerun_sym_022");
    let mut __unsat_rerun_sym_023 = 128;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_023, "__unsat_rerun_sym_023");
    let state = [__unsat_rerun_sym_000; 128];
    let mut state_words = [__unsat_rerun_sym_001; 16];
    let mut i = __unsat_rerun_sym_002;
    while i < __unsat_rerun_sym_003 {
        let j = i * __unsat_rerun_sym_004;
        state_words[i] = u64::from_ne_bytes([
            state[j],
            state[j + __unsat_rerun_sym_005],
            state[j + __unsat_rerun_sym_006],
            state[j + __unsat_rerun_sym_007],
            state[j + __unsat_rerun_sym_008],
            state[j + __unsat_rerun_sym_009],
            state[j + __unsat_rerun_sym_010],
            state[j + __unsat_rerun_sym_011],
        ]);
        i += 1;
    }

    let mut backing = [__unsat_rerun_sym_012; 24];
    let mut k = __unsat_rerun_sym_013;
    while k < __unsat_rerun_sym_014 {
        backing[k] = k as u8;
        k += 1;
    }

    let data = backing.as_ptr();

    let mut out = [__unsat_rerun_sym_015; 128];
    let mut idx = __unsat_rerun_sym_016;
    while idx < __unsat_rerun_sym_017 {
        out[idx] = __unsat_rerun_sym_018;
        idx += 1;
    }

    let _ = state_words;
    let _ = out;

    let mach = ();
    let mut state_storage = [__unsat_rerun_sym_019; 128];
    let mut s = [__unsat_rerun_sym_020; 128];
    let _ = (&mut state_storage, &mut s);

    let mut fake_state = [__unsat_rerun_sym_021; 128];
    let mut n = __unsat_rerun_sym_022;
    while n < __unsat_rerun_sym_023 {
        fake_state[n] = 0;
        n += 1;
    }

    let mut vec_state = [crate::compressor::vec128_storage::default(); 8];
    let _ = &mut vec_state;

    let _ = (mach, data);
}

