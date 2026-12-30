use super::*;

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let user = a.new_funded_account(300);
    let to = a.new_funded_account(0);
    let note = a.make_note(20);
    must("deposit", a.deposit(&user, 300, &note))?;
    let root = a.current_root();
    let proof = a.valid_proof(&note, root, 300);
    must("withdraw", a.withdraw(&to, 300, &note, root, proof))?;

    let schema = a.event_schema();
    let events = a.public_events();
    eq("number of pool events", 2, events.len())?;
    for ev in &events {
        matches_schema(&schema, ev)?;
        if contains(&ev.raw, &note.secret) {
            return Err(mismatch(
                format!("`{}` event omits note secret", ev.kind),
                format!(
                    "`{}` event contains note secret bytes (value withheld)",
                    ev.kind
                ),
            ));
        }
    }
    Ok(())
}
