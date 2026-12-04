#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-174-35-step2-core-rule-885-27b49c6598")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_174_35_step2_supplement_21_27b49c6598() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0u64; 4]);
    let seed = __unsat_rerun_sym_000;
    let _ = <crate::hash::Xx64 as crate::hash::Hasher<highway::Key>>::hash(&key, seed);
}

