use crate::ids::TOR_WAUKI;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tor Wauki: {T}: Tor Wauki deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOR_WAUKI,
        "Tor Wauki",
        "{2}{B}{B}{R}",
        &["Human", "Archer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(2, 0),
        )
        .with_text("{T}: Tor Wauki deals 2 damage to target attacking or blocking creature."),
    )
}
