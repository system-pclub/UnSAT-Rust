#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-180-47-step2-core-rule-885-37ed57b836")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_180_47_step2_supplement_21_37ed57b836() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0u64, 1u64, 2u64, 3u64]);
    let seed = __unsat_rerun_sym_000;
    let _ = <crate::hash::Xx128 as crate::hash::Hasher<highway::Key>>::hash(&key, seed);
}

