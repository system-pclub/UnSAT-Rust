#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-142-50-step2-core-rule-885-d768d79db1")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_142_50_step2_core_rule_885_d768d79db1() {
    let mut __unsat_rerun_sym_000 = 0x1111_2222_3333_4444;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x5555_6666_7777_8888;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x9999_AAAA_BBBB_CCCC;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0xDDDD_EEEE_FFFF_0001;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    use highway::Key;

    let key = Key([
        __unsat_rerun_sym_000,
        __unsat_rerun_sym_001,
        __unsat_rerun_sym_002,
        __unsat_rerun_sym_003,
    ]);

    let _ = <crate::hash::Highway64 as crate::hash::Hasher<Key>>::hash(&key, __unsat_rerun_sym_004);
}

