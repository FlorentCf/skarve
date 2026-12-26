//! Loops over many numbers, several of them at a time.

/// Define a function that is compiled twice: for any processor, and for those with AVX2, which can
/// handle four numbers at once. Both do the same steps for each number, so they give the same
/// digits.
macro_rules! wide_vectors {
    (
        $(#[$doc:meta])*
        $visible:vis fn $name:ident($($argument:ident: $type:ty),* $(,)?) $body:block
    ) => {
        $(#[$doc])*
        $visible fn $name($($argument: $type),*) {
            #[inline(always)]
            fn on_any_processor($($argument: $type),*) $body

            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2")]
                fn with_avx2($($argument: $type),*) {
                    on_any_processor($($argument),*)
                }
                if std::arch::is_x86_feature_detected!("avx2") {
                    // SAFETY: the processor has AVX2.
                    return unsafe { with_avx2($($argument),*) };
                }
            }
            on_any_processor($($argument),*)
        }
    };
}
pub(crate) use wide_vectors;
