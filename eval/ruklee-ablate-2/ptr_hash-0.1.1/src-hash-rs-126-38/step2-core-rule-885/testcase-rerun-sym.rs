#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-126-38-step2-core-rule-885-2266f44e4c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_126_38_step2_core_rule_885_2266f44e4c() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0u64; 4]);
    let _ = <crate::hash::FastMurmur3_128 as crate::hash::Hasher<highway::Key>>::hash(&key, __unsat_rerun_sym_000);
}

