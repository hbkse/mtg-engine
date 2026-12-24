use crate::helpers::*;
use crate::ids::HALL_MONITOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hall Monitor: Haste
// {1}{R}, {T}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALL_MONITOR,
        "Hall Monitor",
        "{R}",
        &["Lizard", "Shaman"],
        1,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{1}{R}, {T}: Target creature can't block this turn."),
    )
}
