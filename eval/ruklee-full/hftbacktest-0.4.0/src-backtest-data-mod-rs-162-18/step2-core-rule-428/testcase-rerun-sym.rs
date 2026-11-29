#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-backtest-data-mod-rs-162-18-step2-core-rule-428-6a203b4958")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_backtest_data_mod_rs_162_18_step2_core_rule_428_6a203b4958() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 255;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut backing = crate::utils::AlignedArray::<u8, 3>::new(__unsat_rerun_sym_000);
    let ptr = backing.as_mut_ptr();

    let data_ptr = crate::backtest::data::DataPtr::new(__unsat_rerun_sym_001);
    let _ = data_ptr.at(__unsat_rerun_sym_002);

    let _ = ptr;
}

