use crate::helpers::*;
use crate::ids::WAIL_OF_WAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wail of War: Choose one —
// • Creatures target opponent controls get -1/-1 until end of turn.
// • Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WAIL_OF_WAR, "Wail of War", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        ),
        (
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
