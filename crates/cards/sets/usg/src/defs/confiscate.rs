use crate::ids::CONFISCATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Confiscate: Enchant permanent. You control enchanted permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONFISCATE,
        "Confiscate",
        "{4}{U}{U}",
        ObjectFilter::permanent(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
