use crate::ids::LANGUISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Languish: All creatures get -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LANGUISH, "Languish", "{2}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: Amount::Fixed(-4),
            toughness: Amount::Fixed(-4),
        },
    )
}
