#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-source-global-alloc-rs-93-31-step2-supplement-13-9a5cb7e766")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_source_global_alloc_rs_93_31_step2_supplement_13_9a5cb7e766() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use core::alloc::Layout;

    let source = crate::source::global_alloc::GlobalAllocSource::new(crate::__klee_synth::AnyGlobalAlloc);
    let mut talc = crate::base::Talc::<
        crate::source::global_alloc::GlobalAllocSource<crate::__klee_synth::AnyGlobalAlloc>,
        crate::base::binning::DefaultBinning,
    >::new(source);

    talc.source.block_size = __unsat_rerun_sym_000;

    let layout = Layout::from_size_align(usize::MAX - __unsat_rerun_sym_001, __unsat_rerun_sym_002).unwrap();
    let _ = <crate::source::global_alloc::GlobalAllocSource<crate::__klee_synth::AnyGlobalAlloc> as crate::source::Source>::acquire(
        &mut talc,
        layout,
    );
}

