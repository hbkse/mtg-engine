use crate::ids::DRAGONLOFT_IDOL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragonloft Idol: As long as you control a Dragon, this creature gets +1/+1 and has flying and trample.
pub fn card() -> CardDefinition {
    let dragon = Condition::Matches {
        what: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Dragon")),
        filter: ObjectFilter::permanent().you_control().subtype("Dragon"),
    };
    CardDefinition::creature(
        DRAGONLOFT_IDOL,
        "Dragonloft Idol",
        "{4}",
        &["Gargoyle"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_long_as(
        dragon.clone(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        dragon.clone(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(Ability::as_long_as(
        dragon,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
