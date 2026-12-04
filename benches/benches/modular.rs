use crate::prelude::*;

pub fn group(criterion: &mut Criterion) {
    const_for!(BITS in BENCH {
        const LIMBS: usize = nlimbs(BITS);

        bench_binop::<BITS, LIMBS, _>(criterion, "reduce_mod", |a, m| a.reduce_mod(m));
        bench_ternary::<BITS, LIMBS, _>(criterion, "add_mod", |a, b, m| a.add_mod(b, m));
        bench_ternary::<BITS, LIMBS, _>(criterion, "mul_mod", |a, b, m| a.mul_mod(b, m));
        bench_ternary::<BITS, LIMBS, _>(criterion, "pow_mod", |a, b, m| a.pow_mod(b, m));
        bench_binop::<BITS, LIMBS, _>(criterion, "inv_mod", |a, m| a.inv_mod(m));
        bench_redc::<BITS, LIMBS>(criterion);
    });
}

fn bench_redc<const BITS: usize, const LIMBS: usize>(criterion: &mut Criterion) {
    let input = <(Uint<BITS, LIMBS>, Uint<BITS, LIMBS>, Uint<BITS, LIMBS>)>::arbitrary().prop_map(
        |(a, b, m)| {
            let m = m | Uint::ONE;
            let inv = Uint::<64, 1>::from(m.as_limbs()[0])
                .inv_ring()
                .unwrap()
                .wrapping_neg();
            (a.reduce_mod(m), b.reduce_mod(m), m, inv.as_limbs()[0])
        },
    );
    bench_arbitrary_with(
        criterion,
        &format!("mul_redc/{BITS}"),
        input.clone(),
        |(a, b, m, inv)| a.mul_redc(b, m, inv),
    );
    bench_arbitrary_with(
        criterion,
        &format!("square_redc/{BITS}"),
        input,
        |(a, _, m, inv)| a.square_redc(m, inv),
    );
}
