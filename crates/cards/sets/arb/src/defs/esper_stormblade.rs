use crate::helpers::*;
use crate::ids::ESPER_STORMBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Esper Stormblade: As long as you control another multicolored permanent, this creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    let condition = || you_control_one(ObjectFilter::permanent().multicolored().other());
    CardDefinition::creature(
        ESPER_STORMBLADE,
        "Esper Stormblade",
        "{W/B}{U}",
        &["Vedalken", "Wizard"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_long_as(
        condition(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        condition(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
