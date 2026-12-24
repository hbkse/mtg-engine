use crate::helpers::*;
use crate::ids::BURDEN_OF_GUILT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Burden of Guilt: Enchant creature
// {1}: Tap enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BURDEN_OF_GUILT,
        "Burden of Guilt",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::Tap(Objects::Attached))
            .with_text("{1}: Tap enchanted creature."),
    )
}
