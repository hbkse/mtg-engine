use crate::helpers::*;
use crate::ids::NIALL_SILVAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Niall Silvain: {G}{G}{G}{G}, {T}: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIALL_SILVAIN,
        "Niall Silvain",
        "{G}{G}{G}",
        &["Ouphe"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}{G}{G}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{G}{G}{G}{G}, {T}: Regenerate target creature."),
    )
}
