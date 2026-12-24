use crate::helpers::*;
use crate::ids::NAYA_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Naya Battlemage: {R}, {T}: Target creature gets +2/+0 until end of turn.
// {W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAYA_BATTLEMAGE,
        "Naya Battlemage",
        "{2}{G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("{R}, {T}: Target creature gets +2/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
}
