use crate::helpers::*;
use crate::ids::THE_PEREGRINE_DYNAMO;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetFilter, TargetSpec,
};

// The Peregrine Dynamo: Haste
// {1}, {T}: Copy target activated or triggered ability you control from another legendary source that's not a commander. You may choose new targets for the copy. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_PEREGRINE_DYNAMO, "The Peregrine Dynamo", "{3}", &["Construct"], 1, 5)
        .also_type(CardType::Artifact)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::with_filter(
                    TargetFilter::stack_ability(ControllerFilter::You).from_source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .supertype(Supertype::Legendary)
                            .other()
                            .with(Predicate::Not(Box::new(Predicate::Commander))),
                    ),
                )],
                Effect::CopyAbility {
                    target: Objects::Target(0),
                },
            )
            .with_text("{1}, {T}: Copy target activated or triggered ability you control from another legendary source that's not a commander. You may choose new targets for the copy."),
        )
}
