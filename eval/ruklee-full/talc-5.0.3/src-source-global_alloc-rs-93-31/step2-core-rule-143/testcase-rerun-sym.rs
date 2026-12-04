#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-source-global-alloc-rs-93-31-step2-core-rule-143-833aca1177")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_source_global_alloc_rs_93_31_step2_core_rule_143_833aca1177() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 15;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    use core::alloc::Layout;

    #[derive(Debug, Clone, Copy)]
    struct TinyBinning;

    impl crate::base::binning::Binning for TinyBinning {
        type AvailabilityBitField = u64;
        const BIN_COUNT: u32 = __unsat_rerun_sym_000;

        fn size_to_bin(_size: usize) -> u32 {
            __unsat_rerun_sym_001
        }
    }

    let source = crate::source::global_alloc::GlobalAllocSource::with_block_size(
        crate::__klee_synth::AnyGlobalAlloc,
        __unsat_rerun_sym_002,
    );

    let mut talc = crate::base::Talc::<_, TinyBinning>::new(source);

    talc.source.block_size = __unsat_rerun_sym_003;

    let layout = Layout::from_size_align(usize::MAX - __unsat_rerun_sym_004, __unsat_rerun_sym_005).unwrap();

    let _ = <crate::source::global_alloc::GlobalAllocSource<crate::__klee_synth::AnyGlobalAlloc> as crate::source::Source>::acquire::<TinyBinning>(
        &mut talc,
        layout,
    );
}

