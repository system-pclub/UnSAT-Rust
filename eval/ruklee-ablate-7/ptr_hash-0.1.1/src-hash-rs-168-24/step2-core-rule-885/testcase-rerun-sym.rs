#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-168-24-step2-core-rule-885-c6c857b887")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_168_24_step2_core_rule_885_c6c857b887() {
    let mut __unsat_rerun_sym_000 = 0x0123_4567_89AB_CDEF;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0x1111_2222_3333_4444, 0x5555_6666_7777_8888, 0x9999_AAAA_BBBB_CCCC, 0xDDDD_EEEE_FFFF_0001]);
    let _ = <crate::hash::Wy64 as crate::hash::Hasher<highway::Key>>::hash(&key, __unsat_rerun_sym_000);
}

