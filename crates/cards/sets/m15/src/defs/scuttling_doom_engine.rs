use crate::ids::SCUTTLING_DOOM_ENGINE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Scuttling Doom Engine: This creature can't be blocked by creatures with power 2 or less.
// When this creature dies, it deals 6 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUTTLING_DOOM_ENGINE,
        "Scuttling Doom Engine",
        "{6}",
        &["Construct"],
        6,
        6,
    )
    .also_type(Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(Planeswalker)),
            ]))],
            Effect::damage(6, 0),
        )
        .with_text(
            "When this creature dies, it deals 6 damage to target opponent or planeswalker.",
        ),
    )
}
