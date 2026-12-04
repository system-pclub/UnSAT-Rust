#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-source-allocator-rs-97-31-step2-core-rule-143-403417ea21")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_source_allocator_rs_97_31_step2_supplement_13_403417ea21() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use allocator_api2::alloc::Layout;

    let source = crate::source::allocator::AllocatorSource::with_block_size(
        allocator_api2::alloc::Global,
        __unsat_rerun_sym_000,
    );

    let mut talc = crate::base::Talc::<crate::source::allocator::AllocatorSource<
        allocator_api2::alloc::Global,
    >, crate::base::binning::DefaultBinning>::new(source);

    let layout = Layout::from_size_align(__unsat_rerun_sym_001, __unsat_rerun_sym_002).unwrap();

    let _ = <crate::source::allocator::AllocatorSource<
        allocator_api2::alloc::Global,
    > as super::Source>::acquire::<crate::base::binning::DefaultBinning>(&mut talc, layout);
}

