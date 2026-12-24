use crate::helpers::*;
use crate::ids::STALKING_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stalking Assassin: {3}{U}, {T}: Tap target creature.
// {3}{B}, {T}: Destroy target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALKING_ASSASSIN,
        "Stalking Assassin",
        "{1}{U}{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{3}{U}, {T}: Tap target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{3}{B}, {T}: Destroy target tapped creature."),
    )
}
