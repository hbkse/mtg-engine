//! Behaviour tests for the black Betrayers of Kamigawa (BOK) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn goryos_vengeance_exiles_the_creature_at_the_next_end_step() {
    let s = Scenario::new()
        .hand(P0, &[GORYOS_VENGEANCE, THROUGH_THE_BREACH, GRIZZLY_BEARS])
        .graveyard(P0, &[AZUSA_LOST_BUT_SEEKING, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = |id: &OracleId| {
        *s.player(P0)
            .graveyard
            .iter()
            .find(|c| s.object(**c).unwrap().card.oracle_id.as_ref() == Some(id))
            .unwrap()
    };
    let azusa = Target::Object(card(&AZUSA_LOST_BUT_SEEKING));
    let giant = Target::Object(card(&HILL_GIANT));
    assert!(try_cast(&s, P0, &GORYOS_VENGEANCE, vec![giant], Payment::from_pool()).is_err());
    // With a declined Through the Breach spliced onto it, whose "that
    // creature" is no creature at all.
    let payment = Payment {
        additional: vec![AdditionalCost::Splice(
            s.find_in_hand(P0, &THROUGH_THE_BREACH).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &GORYOS_VENGEANCE, vec![azusa], payment));
    let s = choose(&s, P0, vec![]);
    let azusa = s.find_on_battlefield(P0, &AZUSA_LOST_BUT_SEEKING).unwrap();
    assert!(s.has_keyword(azusa, Keyword::Haste));
    let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}
