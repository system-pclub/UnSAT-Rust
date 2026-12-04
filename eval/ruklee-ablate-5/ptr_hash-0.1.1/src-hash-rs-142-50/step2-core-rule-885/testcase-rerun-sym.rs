#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-142-50-step2-core-rule-885-39ae63b5d6")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_142_50_step2_supplement_21_39ae63b5d6() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0, 1, 2, 3]);
    let _ = <crate::hash::Highway64 as crate::hash::Hasher<highway::Key>>::hash(&key, __unsat_rerun_sym_000);
}

