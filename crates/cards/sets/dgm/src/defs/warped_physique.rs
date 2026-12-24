use crate::helpers::*;
use crate::ids::WARPED_PHYSIQUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warped Physique: Target creature gets +X/-X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is the number of cards in your hand as it resolves.
    let hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::instant(WARPED_PHYSIQUE, "Warped Physique", "{U}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: hand(),
            toughness: Amount::Scaled(Box::new(hand()), -1),
        },
    )
}
