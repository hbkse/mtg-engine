use crate::helpers::*;
use crate::ids::FIREFIST_STRIKER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;
// Firefist Striker: Battalion — Whenever this creature and at least two other creatures attack, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREFIST_STRIKER,
        "Firefist Striker",
        "{1}{R}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(
            battalion(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, target creature can't block this turn."),
    )
}
