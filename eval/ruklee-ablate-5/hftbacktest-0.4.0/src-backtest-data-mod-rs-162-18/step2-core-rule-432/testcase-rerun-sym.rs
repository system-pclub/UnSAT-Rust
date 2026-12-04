#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-backtest-data-mod-rs-162-18-step2-core-rule-432-4d12714949")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_backtest_data_mod_rs_162_18_step2_core_rule_425_4d12714949() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 255;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let data_ptr = crate::backtest::data::DataPtr::new(__unsat_rerun_sym_000);
    let _ = data_ptr.at(__unsat_rerun_sym_001);
}

