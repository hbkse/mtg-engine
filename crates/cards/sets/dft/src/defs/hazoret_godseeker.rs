use crate::helpers::*;
use crate::ids::HAZORET_GODSEEKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hazoret, Godseeker: Indestructible, haste
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {1}, {T}: Target creature with power 2 or less can't be blocked this turn.
// Hazoret can't attack or block unless you have max speed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZORET_GODSEEKER,
        "Hazoret, Godseeker",
        "{1}{R}",
        &["God"],
        5,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Indestructible, Keyword::Haste])
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{1}, {T}: Target creature with power 2 or less can't be blocked this turn."),
    )
    .with_ability(self_static(
        mtg_engine_core::effect::Condition::Not(Box::new(
            mtg_engine_core::effect::Condition::max_speed(),
        )),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
}
