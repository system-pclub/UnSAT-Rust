#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-boxed-rs-19-14-file-core-api-3151f27ca2cdb76d992786f5-rule-002-ed987dc54c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_boxed_rs_19_14_file_core_api_3151f27ca2cdb76d992786f5_rule_002_ed987dc54c() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let _ = crate::boxed::Box::<u8>::new(__unsat_rerun_sym_000);
}

