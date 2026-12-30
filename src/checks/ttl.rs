use super::*;

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let ttl = a.documented_ttl_ledgers();
    let user = a.new_funded_account(1_000);
    let to = a.new_funded_account(0);
    let n1 = a.make_note(30);
    let n2 = a.make_note(31);
    must("deposit 1", a.deposit(&user, 400, &n1))?;
    let root1 = a.current_root();
    must("deposit 2", a.deposit(&user, 600, &n2))?;

    // The test host restores expired persistent entries on access, so a missing
    // extension is invisible to contract calls. Read the TTLs instead.
    at_least("pool state TTL after writing", ttl, a.min_state_ttl())?;

    // Half the documented lifetime later, a normal withdrawal still works.
    a.advance_ledgers(ttl / 2);
    at_least(
        "pool state TTL at half lifetime",
        ttl - ttl / 2,
        a.min_state_ttl(),
    )?;
    let pool_before = a.pool_balance();
    let p = a.valid_proof(&n1, root1, 400);
    must(
        &format!("withdraw {} ledgers after deposit", ttl / 2),
        a.withdraw(&to, 400, &n1, root1, p),
    )?;

    // A used note must still read as used well inside the documented lifetime
    // counted from the spend.
    let later = ttl / 2 + ttl / 4;
    a.advance_ledgers(later);
    if !a.is_spent(&n1) {
        return Err(mismatch(
            format!("used note still marked used {later} ledgers after spend"),
            "used marker unreadable or cleared",
        ));
    }
    let root = a.current_root();
    let p = a.valid_proof(&n1, root, 400);
    must_reject("replay of used note", a.withdraw(&to, 400, &n1, root, p))?;
    eq("pool custody", pool_before - 400, a.pool_balance())
}

fn at_least(what: &str, minimum: u32, observed: u32) -> CheckResult {
    if observed >= minimum {
        Ok(())
    } else {
        Err(mismatch(
            format!("{what} >= {minimum} ledgers"),
            format!("{what} = {observed} ledgers"),
        ))
    }
}
