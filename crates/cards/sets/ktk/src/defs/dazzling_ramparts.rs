use crate::helpers::*;
use crate::ids::DAZZLING_RAMPARTS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dazzling Ramparts: Defender
// {1}{W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAZZLING_RAMPARTS,
        "Dazzling Ramparts",
        "{4}{W}",
        &["Wall"],
        0,
        7,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}: Tap target creature."),
    )
}
