#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-hash-rs-142-50-file-core-api-f9d16e278f76e84cdecdf4f0-rule-005-3696384b18")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_hash_rs_142_50_file_core_api_f9d16e278f76e84cdecdf4f0_rule_005_3696384b18() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let key = highway::Key([0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210, 0x1111_2222_3333_4444, 0x5555_6666_7777_8888]);
    let _ = <crate::hash::Highway64 as crate::hash::Hasher<highway::Key>>::hash(&key, __unsat_rerun_sym_000);
}

