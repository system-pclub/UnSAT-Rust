#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-174-35-step2-supplement-21-27b49c6598")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_174_35_step2_supplement_21_27b49c6598() {
    let mut __unsat_rerun_sym_000 = 0xfeed_face_cafe_babe;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let key = highway::Key([0x1122_3344_5566_7788, 0x99aa_bbcc_ddee_ff00, 0x0102_0304_0506_0708, 0x1111_2222_3333_4444]);
    let seed = __unsat_rerun_sym_000;

    let _ = <crate::hash::Xx64 as crate::hash::Hasher<highway::Key>>::hash(&key, seed);

    let short = highway::Key([1, 2, 3, 4]);
    let _ = <crate::hash::Xx64 as crate::hash::Hasher<highway::Key>>::hash(&short, __unsat_rerun_sym_001);
}

