use crate::helpers::*;
use crate::ids::PRUDENT_FATESEER_PEER_REVIEW;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Prudent Fateseer: This creature enters prepared. Whenever you scry or surveil, creatures you control get +1/+0 until end of turn. This ability triggers only once each turn.
// // Peer Review: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRUDENT_FATESEER_PEER_REVIEW,
        "Prudent Fateseer",
        "{1}{W/U}{W/U}",
        &["Dwarf", "Wizard"],
        1,
        4,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::AnyOf(vec![
                Trigger::scries(Who::You),
                Trigger::surveils(Who::You),
            ]),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever you scry or surveil, creatures you control get +1/+0 until end of turn. This ability triggers only once each turn."),
    )
    .with_prepare_spell(peer_review(PRUDENT_FATESEER_PEER_REVIEW))
}
