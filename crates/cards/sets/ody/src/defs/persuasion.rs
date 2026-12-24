use crate::ids::PERSUASION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Persuasion: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PERSUASION,
        "Persuasion",
        "{3}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
