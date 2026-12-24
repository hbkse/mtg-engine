use crate::helpers::*;
use crate::ids::RATHI_TRAPPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rathi Trapper: {B}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RATHI_TRAPPER,
        "Rathi Trapper",
        "{1}{B}",
        &["Human", "Rebel", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{B}, {T}: Tap target creature."),
    )
}
