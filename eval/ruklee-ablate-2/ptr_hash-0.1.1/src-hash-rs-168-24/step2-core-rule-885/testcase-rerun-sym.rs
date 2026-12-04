#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-168-24-step2-core-rule-885-c6c857b887")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_168_24_step2_core_rule_885_c6c857b887() {
    let mut __unsat_rerun_sym_000 = 0x1122_3344_5566_7788;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x99aa_bbcc_ddee_ff00;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x0102_0304_0506_0708;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0x1111_2222_3333_4444;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    use highway::Key;

    let key = Key([
        __unsat_rerun_sym_000,
        __unsat_rerun_sym_001,
        __unsat_rerun_sym_002,
        __unsat_rerun_sym_003,
    ]);
    let seed = __unsat_rerun_sym_004;

    let _ = <crate::hash::Wy64 as crate::hash::Hasher<Key>>::hash(&key, seed);
}

