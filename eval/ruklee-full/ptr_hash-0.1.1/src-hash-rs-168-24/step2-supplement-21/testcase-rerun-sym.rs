#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-168-24-step2-supplement-21-25c1a473d4")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_168_24_step2_supplement_21_25c1a473d4() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0u64, 1u64, 2u64, 3u64]);
    let _ = <crate::hash::Wy64 as crate::hash::Hasher<highway::Key>>::hash(&key, __unsat_rerun_sym_000);
}

