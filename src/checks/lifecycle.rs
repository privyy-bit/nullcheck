use super::*;

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let user = a.new_funded_account(2_000);
    let to = a.new_funded_account(0);
    let n1 = a.make_note(10);
    let n2 = a.make_note(11);
    must("deposit 1", a.deposit(&user, 1_000, &n1))?;
    let root1 = a.current_root();
    must("deposit 2", a.deposit(&user, 1_000, &n2))?;

    // Documented root policy: historical roots stay valid.
    if !a.is_known_root(root1) {
        return Err(mismatch(
            "historical root stays known",
            "historical root unknown",
        ));
    }
    let proof = a.valid_proof(&n1, root1, 1_000);
    must(
        "withdraw against historical root",
        a.withdraw(&to, 1_000, &n1, root1, proof),
    )?;
    if !a.is_spent(&n1) {
        return Err(mismatch("note used after withdrawal", "note not used"));
    }

    // Double spend is rejected and changes nothing; the note stays used.
    let before = snapshot(a, &[&n1, &n2], &[&user, &to]);
    let again = a.valid_proof(&n1, root1, 1_000);
    must_reject("double spend", a.withdraw(&to, 1_000, &n1, root1, again))?;
    same_state(
        "after double spend",
        &before,
        &snapshot(a, &[&n1, &n2], &[&user, &to]),
    )?;
    if !a.is_spent(&n1) {
        return Err(mismatch("used note stays used", "note became unspent"));
    }

    // A root the pool never produced is rejected.
    let mut bogus = a.current_root();
    bogus[31] ^= 0xa5;
    if a.is_known_root(bogus) {
        return Err(mismatch(
            "unknown root is not known",
            "unknown root reported known",
        ));
    }
    let p = a.valid_proof(&n2, bogus, 1_000);
    must_reject(
        "withdraw against unknown root",
        a.withdraw(&to, 1_000, &n2, bogus, p),
    )?;
    same_state(
        "after unknown root",
        &before,
        &snapshot(a, &[&n1, &n2], &[&user, &to]),
    )?;

    // Withdrawing more than custody is rejected.
    let root = a.current_root();
    let p = a.valid_proof(&n2, root, 5_000);
    must_reject(
        "withdraw above custody",
        a.withdraw(&to, 5_000, &n2, root, p),
    )?;
    same_state(
        "after over-custody withdraw",
        &before,
        &snapshot(a, &[&n1, &n2], &[&user, &to]),
    )
}
