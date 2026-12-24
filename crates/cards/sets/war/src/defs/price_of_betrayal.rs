use crate::ids::PRICE_OF_BETRAYAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Price of Betrayal: Remove up to five counters from target artifact, creature, planeswalker, or opponent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRICE_OF_BETRAYAL, "Price of Betrayal", "{B}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Planeswalker,
            ])),
            TargetFilter::Player(ControllerFilter::Opponent),
        ]))],
        // Rules 122.1 / 122.1f: an opponent's counters are poison counters.
        Effect::remove_up_to_counters(Objects::Target(0), 5),
    )
}
