#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-149-63-step2-core-rule-885-d61c1b08af")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_149_63_step2_core_rule_885_d61c1b08af() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use highway::Key;

    let key = Key([0u64; 4]);
    let _ = <crate::hash::Highway128 as crate::hash::Hasher<Key>>::hash(&key, __unsat_rerun_sym_000);
}

