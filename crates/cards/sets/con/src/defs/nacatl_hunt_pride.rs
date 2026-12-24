use crate::helpers::*;
use crate::ids::NACATL_HUNT_PRIDE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Nacatl Hunt-Pride: Vigilance
// {R}, {T}: Target creature can't block this turn.
// {G}, {T}: Target creature blocks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NACATL_HUNT_PRIDE,
        "Nacatl Hunt-Pride",
        "{5}{W}",
        &["Cat", "Warrior"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{R}, {T}: Target creature can't block this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
        )
        .with_text("{G}, {T}: Target creature blocks this turn if able."),
    )
}
