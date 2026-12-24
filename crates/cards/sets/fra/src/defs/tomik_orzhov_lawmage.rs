use crate::helpers::*;
use crate::ids::TOMIK_ORZHOV_LAWMAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tomik, Orzhov Lawmage: Flying
// Planeswalkers you control have "No more than one creature can attack this planeswalker each combat."
// {T}: Target creature with a +1/+1 counter on it gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOMIK_ORZHOV_LAWMAGE,
        "Tomik, Orzhov Lawmage",
        "{1}{W}",
        &["Human", "Advisor"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: planeswalkers_you_control(),
        ability: Box::new(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxAttackersEachCombat(1),
        })),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text(
            "{T}: Target creature with a +1/+1 counter on it gains flying until end of turn.",
        ),
    )
}
