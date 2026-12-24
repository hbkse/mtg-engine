use crate::ids::DWARVEN_THAUMATURGIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Dwarven Thaumaturgist: {T}: Switch target creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_THAUMATURGIST,
        "Dwarven Thaumaturgist",
        "{2}{R}",
        &["Dwarf", "Shaman"],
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
