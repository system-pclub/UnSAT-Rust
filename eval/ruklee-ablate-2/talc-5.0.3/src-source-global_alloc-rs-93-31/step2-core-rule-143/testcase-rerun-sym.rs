#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-source-global-alloc-rs-93-31-step2-core-rule-143-833aca1177")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_source_global_alloc_rs_93_31_step2_core_rule_143_833aca1177() {
    let mut __unsat_rerun_sym_000 = 1024;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use core::alloc::Layout;

    let mut talc = crate::base::Talc::<crate::source::GlobalAllocSource<crate::__klee_synth::AnyGlobalAlloc>, crate::base::binning::DefaultBinning>::new(
        crate::source::GlobalAllocSource::new(crate::__klee_synth::AnyGlobalAlloc),
    );

    let layout = Layout::from_size_align(usize::MAX - __unsat_rerun_sym_000, __unsat_rerun_sym_001).unwrap();

    let _ = <crate::source::GlobalAllocSource<crate::__klee_synth::AnyGlobalAlloc> as crate::source::Source>::acquire(
        &mut talc,
        layout,
    );
}

