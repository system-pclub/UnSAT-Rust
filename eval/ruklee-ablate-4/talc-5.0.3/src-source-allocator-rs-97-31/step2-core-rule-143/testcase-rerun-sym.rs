#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-source-allocator-rs-97-31-step2-core-rule-143-403417ea21")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_source_allocator_rs_97_31_step2_supplement_13_403417ea21() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    use core::alloc::Layout;
    use core::ptr::NonNull;

    let mut backing = [__unsat_rerun_sym_000; 4096];

    let source = crate::source::allocator::AllocatorSource::with_block_size(
        allocator_api2::alloc::Global,
        __unsat_rerun_sym_001,
    );
    let mut talc = crate::base::Talc::<_, crate::DefaultBinning>::new(source);

    talc.source.block_size = __unsat_rerun_sym_002;
    talc.source.allocation_chain = Some(NonNull::from(&mut talc.source.block_size).cast());

    talc.source.block_size = __unsat_rerun_sym_003;

    let layout = Layout::from_size_align(__unsat_rerun_sym_004, __unsat_rerun_sym_005).unwrap();

    let _ = <crate::source::allocator::AllocatorSource<allocator_api2::alloc::Global> as crate::source::Source>::acquire(
        &mut talc,
        layout,
    );

    let _ = backing.as_mut_ptr();
}

