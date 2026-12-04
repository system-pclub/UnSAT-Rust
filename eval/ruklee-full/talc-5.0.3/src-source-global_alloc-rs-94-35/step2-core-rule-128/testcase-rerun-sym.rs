#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-source-global-alloc-rs-94-35-step2-core-rule-128-8d88ac11fc")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_source_global_alloc_rs_94_35_step2_core_rule_128_8d88ac11fc() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use core::alloc::Layout;
    use crate::source::Source;

    let source = crate::source::global_alloc::GlobalAllocSource::new(crate::__klee_synth::AnyGlobalAlloc);
    let mut talc = crate::base::Talc::<
        crate::source::global_alloc::GlobalAllocSource<crate::__klee_synth::AnyGlobalAlloc>,
        crate::base::binning::DefaultBinning,
    >::new(source);

    let layout = Layout::from_size_align(__unsat_rerun_sym_000, __unsat_rerun_sym_001).unwrap();

    let _ = <crate::source::global_alloc::GlobalAllocSource<crate::__klee_synth::AnyGlobalAlloc> as Source>::acquire(
        &mut talc,
        layout,
    );
}

