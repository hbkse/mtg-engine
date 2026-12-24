use crate::ids::PARALLAX_DEMENTIA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Parallax Dementia: Enchant creature
// Fading 1 (This enchantment enters with one fade counter on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Enchanted creature gets +3/+2.
// When this Aura leaves the battlefield, destroy enchanted creature. That creature can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PARALLAX_DEMENTIA,
        "Parallax Dementia",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .fading(1)
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
    // Rule 603.10a: what it enchanted as it left.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::destroy_no_regeneration(Objects::Attached),
        )
        .with_text("When this Aura leaves the battlefield, destroy enchanted creature. That creature can't be regenerated."),
    )
}
