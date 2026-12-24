use crate::ids::WITCHS_VENGEANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Witch's Vengeance: Creatures of the creature type of your choice get -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WITCHS_VENGEANCE, "Witch's Vengeance", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().chosen_type()),
                power: Amount::Fixed(-3),
                toughness: Amount::Fixed(-3),
            },
        ]),
    )
}
