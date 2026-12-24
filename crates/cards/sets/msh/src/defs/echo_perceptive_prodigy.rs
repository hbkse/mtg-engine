use crate::helpers::*;
use crate::ids::ECHO_PERCEPTIVE_PRODIGY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Echo, Perceptive Prodigy: Vigilance
// {1}, {T}: Copy target activated or triggered ability you control from a creature source. You may choose new targets for the copy. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECHO_PERCEPTIVE_PRODIGY,
        "Echo, Perceptive Prodigy",
        "{2}{U}",
        &["Human", "Hero"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::stack_ability(ControllerFilter::You).from_source(ObjectFilter::creature()))],
            Effect::CopyAbility { target: Objects::Target(0) },
        )
        .with_text("{1}, {T}: Copy target activated or triggered ability you control from a creature source. You may choose new targets for the copy."),
    )
}
