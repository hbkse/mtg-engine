use crate::helpers::*;
use crate::ids::GAEAS_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gaea's Embrace: Enchant creature
// Enchanted creature gets +3/+3 and has trample.
// {G}: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GAEAS_EMBRACE,
        "Gaea's Embrace",
        "{2}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{G}: Regenerate enchanted creature."),
    )
}
