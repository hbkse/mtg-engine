//! Behaviour tests for the black cards of the Jurassic World Collection
//! (REX): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Spitting Dilophosaurus: a -1/-1 counter on up to one target creature as
/// it enters or attacks; an opponent's creature with one can't block.
#[test]
fn spitting_dilophosaurus_counters_stop_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITTING_DILOPHOSAURUS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .build();
    let (me, giant, wurm) = (
        bf(&s, P0, &SPITTING_DILOPHOSAURUS),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &CRAW_WURM),
    );
    let s = attack(&at_declare_attackers(&s), P0, &[me], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(pt(&s, giant), (2, 2));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, me)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wurm, me)]).is_ok());
}

/// Entering, with no target chosen; your own creature with a counter may
/// block, and the opponent's one with another kind of counter.
#[test]
fn spitting_dilophosaurus_enters_and_restricts_only_opponents() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPITTING_DILOPHOSAURUS, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    assert!(try_declare_blocks(&s, P0, &[(bf(&s, P0, &HILL_GIANT), bears)]).is_ok());

    let s = Scenario::new()
        .hand(P0, &[SPITTING_DILOPHOSAURUS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPITTING_DILOPHOSAURUS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}
