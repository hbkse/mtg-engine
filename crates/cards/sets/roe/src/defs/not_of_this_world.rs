use crate::ids::NOT_OF_THIS_WORLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Not of This World: This spell costs {7} less to cast if it targets a spell or ability that targets a creature you control with power 7 or greater.
// Counter target spell or ability that targets a permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOT_OF_THIS_WORLD, "Not of This World", "{7}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Eldrazi"])
        .with_ability(Ability::CostsLess {
            amount: 7,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::TargetsOf(Box::new(Objects::Target(0))),
                filter: ObjectFilter::creature().you_control().min_power(7),
            }),
        })
        .spell(
            vec![TargetSpec::spell_or_ability_that_targets(
                Some(ObjectFilter::permanent().you_control()),
                None,
            )],
            Effect::counter(0),
        )
}
