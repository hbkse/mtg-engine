use crate::helpers::*;
use crate::ids::DRUID_OF_THE_SPADE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Druid of the Spade: As long as you control a token, this creature gets +2/+0 and has trample.
pub fn card() -> CardDefinition {
    let token = || you_control_one(ObjectFilter::permanent().you_control().token(true));
    CardDefinition::creature(
        DRUID_OF_THE_SPADE,
        "Druid of the Spade",
        "{2}{G}",
        &["Rabbit", "Druid"],
        2,
        3,
    )
    .with_ability(self_static(
        token(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        token(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
