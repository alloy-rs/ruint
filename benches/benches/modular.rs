use crate::prelude::*;

pub fn group(criterion: &mut Criterion) {
    const_for!(BITS in BENCH {
        const LIMBS: usize = nlimbs(BITS);

        bench_binop::<BITS, LIMBS, _>(criterion, "reduce_mod", |a, m| a.reduce_mod(m));
        bench_ternary::<BITS, LIMBS, _>(criterion, "add_mod", |a, b, m| a.add_mod(b, m));
        bench_ternary::<BITS, LIMBS, _>(criterion, "mul_mod", |a, b, m| a.mul_mod(b, m));
        bench_ternary::<BITS, LIMBS, _>(criterion, "pow_mod", |a, b, m| a.pow_mod(b, m));
        bench_binop::<BITS, LIMBS, _>(criterion, "inv_mod", |a, m| a.inv_mod(m));
    });

    bench_inv_mod_odd::<256, 4>(criterion);
    bench_inv_mod_odd::<384, 6>(criterion);
    // BN254 base field.
    bench_prime(
        criterion,
        "bn254",
        uint!(0x30644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d87cfd47_U256),
    );
    // BLS12-381 base field.
    bench_prime(
        criterion,
        "bls12_381",
        uint!(0x1a0111ea397fe69a4b1ba7b6434bacd764774b84f38512bf6730d2a0f6b0f6241eabfffeb153ffffb9feffffffffaaab_U384),
    );
}

fn bench_inv_mod_odd<const BITS: usize, const LIMBS: usize>(criterion: &mut Criterion) {
    bench_arbitrary_with(
        criterion,
        &format!("inv_mod/odd/{BITS}"),
        <(Uint<BITS, LIMBS>, Uint<BITS, LIMBS>)>::arbitrary().prop_map(|(a, m)| {
            let m = m | Uint::ONE;
            (a.reduce_mod(m), m)
        }),
        |(a, m)| a.inv_mod(m),
    );
}

fn bench_prime<const BITS: usize, const LIMBS: usize>(
    criterion: &mut Criterion,
    name: &str,
    p: Uint<BITS, LIMBS>,
) {
    bench_arbitrary_with(
        criterion,
        &format!("inv_mod/{name}/{BITS}"),
        Uint::<BITS, LIMBS>::arbitrary().prop_map(move |a| a.reduce_mod(p)),
        move |a| a.inv_mod(p),
    );
    bench_arbitrary_with(
        criterion,
        &format!("pow_mod/{name}/{BITS}"),
        <(Uint<BITS, LIMBS>, Uint<BITS, LIMBS>)>::arbitrary()
            .prop_map(move |(a, e)| (a.reduce_mod(p), e)),
        move |(a, e)| a.pow_mod(e, p),
    );
}
