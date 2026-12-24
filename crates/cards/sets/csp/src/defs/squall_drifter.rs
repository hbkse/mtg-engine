use crate::helpers::*;
use crate::ids::SQUALL_DRIFTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Squall Drifter: Flying
// {W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUALL_DRIFTER,
        "Squall Drifter",
        "{1}{W}",
        &["Elemental"],
        1,
        1,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
}
