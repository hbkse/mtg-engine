use crate::ids::MERFOLK_THAUMATURGIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Merfolk Thaumaturgist: {T}: Switch target creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_THAUMATURGIST,
        "Merfolk Thaumaturgist",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::SwitchPowerToughness,
            ),
        )
        .with_text("{T}: Switch target creature's power and toughness until end of turn."),
    )
}
