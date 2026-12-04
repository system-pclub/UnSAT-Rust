#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-70-9-step2-core-rule-132-93f879bbce")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_70_9_step2_core_rule_132_93f879bbce() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use std::alloc::Layout;

    let layout = Layout::from_size_align(__unsat_rerun_sym_000, __unsat_rerun_sym_001).unwrap();
    let p = std::ptr::NonNull::<u8>::dangling().as_ptr();

    dealloc(p, layout);
}

