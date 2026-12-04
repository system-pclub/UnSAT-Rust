#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-207-22-step2-core-rule-885-1cc22be9a5")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_207_22_step2_supplement_21_1cc22be9a5() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0, 0, 0, 0]);
    let seed = __unsat_rerun_sym_000;
    let _ = <crate::hash::Spooky64 as crate::hash::Hasher<highway::Key>>::hash(&key, seed);
}

