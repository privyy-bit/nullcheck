use super::*;

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let user = a.new_funded_account(500);
    let to = a.new_funded_account(0);
    let note = a.make_note(3);
    must("deposit", a.deposit(&user, 500, &note))?;
    let root = a.current_root();

    let before = snapshot(a, &[&note], &[&user, &to]);
    let bad = a.invalid_proof(&note, root, 500);
    must_reject(
        "withdraw with invalid proof",
        a.withdraw(&to, 500, &note, root, bad),
    )?;
    let after = snapshot(a, &[&note], &[&user, &to]);
    same_state("after rejected proof", &before, &after)?;

    // Valid proof for a different amount is also an invalid input.
    let wrong_amount = a.valid_proof(&note, root, 499);
    must_reject(
        "withdraw with proof for another amount",
        a.withdraw(&to, 500, &note, root, wrong_amount),
    )?;
    let after2 = snapshot(a, &[&note], &[&user, &to]);
    same_state("after proof/amount mismatch", &before, &after2)?;

    // The note must still be spendable with a valid proof.
    let good = a.valid_proof(&note, root, 500);
    must(
        "withdraw with valid proof afterwards",
        a.withdraw(&to, 500, &note, root, good),
    )
}
