#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-boxed-rs-19-14-file-core-api-3151f27ca2cdb76d992786f5-rule-001-ba23b0f320")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_boxed_rs_19_14_file_core_api_3151f27ca2cdb76d992786f5_rule_001_ba23b0f320() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let b = crate::boxed::Box::new(__unsat_rerun_sym_000);
    let _ = b;
}

