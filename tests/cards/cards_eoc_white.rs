//! Edge of Eternities Commander (EOC) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Patrolling Peacemaker: enters with two +1/+1 counters; an opponent's
/// crime proliferates, before what committed it resolves.
#[test]
fn patrolling_peacemaker_proliferates_for_an_opponents_crime() {
    let s = Scenario::new()
        .hand(P0, &[PATROLLING_PEACEMAKER, SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = play(&s, P0, &PATROLLING_PEACEMAKER, vec![]);
    let id = bf(&s, P0, &PATROLLING_PEACEMAKER);
    assert_eq!(pt(&s, id), (2, 2));
    // Your own crime doesn't count.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = act(&resolve_top(&s), GameAction::pass(P0));
    // Nor their spell that targets only their own.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let own = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(own.stack.len(), 1);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(id)]);
    assert_eq!(pt(&s, id), (3, 3));
    let s = resolve_top(&s);
    assert!(s.battlefield.contains(&id), "it outgrew the Shock");
}
