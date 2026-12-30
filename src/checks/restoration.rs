use super::*;

/// Archive everything, then use the pool normally. Persistent and instance
/// entries come back unchanged; temporary entries are gone for good, so a pool
/// that keeps needed state there fails here.
pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let user = a.new_funded_account(1_000);
    let to = a.new_funded_account(0);
    let n1 = a.make_note(40);
    let n2 = a.make_note(41);
    must("deposit 1", a.deposit(&user, 400, &n1))?;
    let root1 = a.current_root();
    must("deposit 2", a.deposit(&user, 600, &n2))?;
    let p = a.valid_proof(&n1, root1, 400);
    must(
        "withdraw before archival",
        a.withdraw(&to, 400, &n1, root1, p),
    )?;
    let root = a.current_root();
    let pool_before = a.pool_balance();

    a.archive_all_state();

    if !a.is_spent(&n1) {
        return Err(mismatch(
            "used note still marked used after restoration",
            "used marker lost",
        ));
    }
    if a.is_spent(&n2) {
        return Err(mismatch(
            "unused note still unused after restoration",
            "unused note marked used",
        ));
    }
    if !a.is_known_root(root1) {
        return Err(mismatch(
            "historical root known after restoration",
            "historical root lost",
        ));
    }
    eq("root unchanged by restoration", root, a.current_root())?;
    eq(
        "pool custody after restoration",
        pool_before,
        a.pool_balance(),
    )?;

    let replay = a.valid_proof(&n1, root1, 400);
    must_reject(
        "replay of used note after restoration",
        a.withdraw(&to, 400, &n1, root1, replay),
    )?;
    let p = a.valid_proof(&n2, root, 600);
    must(
        "withdraw of unused note after restoration",
        a.withdraw(&to, 600, &n2, root, p),
    )?;
    eq("pool custody", pool_before - 600, a.pool_balance())
}
