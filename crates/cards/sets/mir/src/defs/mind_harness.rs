use crate::ids::MIND_HARNESS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mind Harness: Enchant red or green creature
// Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MIND_HARNESS,
        "Mind Harness",
        "{U}",
        ObjectFilter::creature()
            .color(Color::Red)
            .color(Color::Green),
    )
    .with_ability(Ability::cumulative_upkeep("{1}"))
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
