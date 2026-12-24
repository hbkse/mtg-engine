use crate::helpers::*;
use crate::ids::WEAVER_OF_HARMONY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetFilter, TargetSpec,
};

// Weaver of Harmony: Other enchantment creatures you control get +1/+1.
// {G}, {T}: Copy target activated or triggered ability you control from an enchantment source. You may choose new targets for the copy. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEAVER_OF_HARMONY,
        "Weaver of Harmony",
        "{1}{G}",
        &["Snake", "Druid"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::anthem(
        creatures_you_control()
            .with(Predicate::Type(vec![CardType::Enchantment]))
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::stack_ability(ControllerFilter::You).from_source(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment)))],
            Effect::CopyAbility { target: Objects::Target(0) },
        )
        .with_text("{G}, {T}: Copy target activated or triggered ability you control from an enchantment source. You may choose new targets for the copy. (Mana abilities can't be targeted.)"),
    )
}
