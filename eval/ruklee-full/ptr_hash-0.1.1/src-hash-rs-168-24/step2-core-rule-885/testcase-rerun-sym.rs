#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-168-24-step2-core-rule-885-c6c857b887")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_168_24_step2_core_rule_885_c6c857b887() {
    let mut __unsat_rerun_sym_000 = 0xfeed_face_cafe_babe;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0x1122_3344_5566_7788, 0x99aa_bbcc_ddee_ff00, 0x0102_0304_0506_0708, 0x1111_2222_3333_4444]);
    let seed = __unsat_rerun_sym_000;
    let _ = <crate::hash::Wy64 as crate::hash::Hasher<highway::Key>>::hash(&key, seed);
}

