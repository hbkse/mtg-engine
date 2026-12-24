use crate::helpers::*;
use crate::ids::JOLRAELS_FAVOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jolrael's Favor: Flash
// Enchant creature
// {1}{G}: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        JOLRAELS_FAVOR,
        "Jolrael's Favor",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{1}{G}: Regenerate enchanted creature."),
    )
}
