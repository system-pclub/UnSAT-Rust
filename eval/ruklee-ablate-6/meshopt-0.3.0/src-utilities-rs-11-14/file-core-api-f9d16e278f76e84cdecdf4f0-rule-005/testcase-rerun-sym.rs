#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-utilities-rs-11-14-file-core-api-f9d16e278f76e84cdecdf4f0-rule-005-ba51f9c9a4")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_utilities_rs_11_14_file_core_api_f9d16e278f76e84cdecdf4f0_rule_005_ba51f9c9a4() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [__unsat_rerun_sym_000; 1];
    let typed: &[u8] = &backing[..1];
    let _ = crate::utilities::typed_to_bytes(typed);
}

