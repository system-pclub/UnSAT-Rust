#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-70-9-step2-core-rule-131-c479ba4fd6")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_70_9_step2_supplement_15_c479ba4fd6() {
    let mut __unsat_rerun_sym_000 = 18374686479671623680usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let layout = Layout::from_size_align(__unsat_rerun_sym_000, __unsat_rerun_sym_001).unwrap();
    let p = core::ptr::null_mut::<u8>();
    dealloc(p, layout);
}

