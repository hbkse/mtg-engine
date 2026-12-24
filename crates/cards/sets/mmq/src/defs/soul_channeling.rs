use crate::ids::SOUL_CHANNELING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Soul Channeling: Enchant creature
// Pay 2 life: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SOUL_CHANNELING,
        "Soul Channeling",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("Pay 2 life: Regenerate enchanted creature."),
    )
}
