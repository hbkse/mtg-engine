use crate::helpers::*;
use crate::ids::SOULSWORN_SPIRIT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soulsworn Spirit: This creature can't be blocked.
// When this creature enters, detain target creature an opponent controls. (Until your next turn, that creature can't attack or block and its activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULSWORN_SPIRIT,
        "Soulsworn Spirit",
        "{3}{U}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::detain(Objects::Target(0)),
        )
        .with_text("When this creature enters, detain target creature an opponent controls."),
    )
}
