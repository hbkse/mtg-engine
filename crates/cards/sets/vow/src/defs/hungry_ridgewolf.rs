use crate::helpers::*;
use crate::ids::HUNGRY_RIDGEWOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hungry Ridgewolf: As long as you control another Wolf or Werewolf, this creature gets +1/+0 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNGRY_RIDGEWOLF,
        "Hungry Ridgewolf",
        "{1}{R}",
        &["Wolf"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()]))
                .you_control()
                .other(),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()]))
                .you_control()
                .other(),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
