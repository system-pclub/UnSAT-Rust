#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-source-allocator-rs-97-31-file-core-api-08d9cfec803b348f04956373-rule-003-6d527a9bfe")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_source_allocator_rs_97_31_file_core_api_08d9cfec803b348f04956373_rule_003_6d527a9bfe() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 511;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use core::alloc::Layout;
    use allocator_api2::alloc::Global;

    let source = crate::source::allocator::AllocatorSource::with_block_size(Global, __unsat_rerun_sym_000);
    let mut cell = crate::cell::TalcCell::<crate::source::allocator::AllocatorSource<Global>, crate::base::binning::DefaultBinning>::new(source);

    let talc = cell.get_mut();
    let _ = talc.source.block_size;

    let layout = Layout::from_size_align(usize::MAX - __unsat_rerun_sym_001, __unsat_rerun_sym_002).unwrap();
    let _ = <crate::source::allocator::AllocatorSource<Global> as crate::source::Source>::acquire::<crate::base::binning::DefaultBinning>(talc, layout);
}

