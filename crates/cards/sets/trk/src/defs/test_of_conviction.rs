use crate::helpers::*;
use crate::ids::TEST_OF_CONVICTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Test of Conviction: Choose one —
// • Battle Stations — Put a +1/+1 counter on each creature you control.
// • Begin Negotiations — Target opponent draws a card. You draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEST_OF_CONVICTION, "Test of Conviction", "{1}{W}").modal(vec![
        (
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        ),
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                Effect::draw(2),
            ]),
        ),
    ])
}
