use crate::helpers::*;
use crate::ids::REGENERATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Regeneration: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// {G}: Regenerate enchanted creature. (The next time that creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REGENERATION,
        "Regeneration",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{G}: Regenerate enchanted creature."),
    )
}
