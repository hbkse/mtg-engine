use crate::helpers::*;
use crate::ids::MOTHRIDER_PATROL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mothrider Patrol: Flying
// {3}{W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOTHRIDER_PATROL,
        "Mothrider Patrol",
        "{W}",
        &["Fox", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{3}{W}, {T}: Tap target creature."),
    )
}
