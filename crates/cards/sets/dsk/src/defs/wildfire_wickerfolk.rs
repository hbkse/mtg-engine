use crate::helpers::*;
use crate::ids::WILDFIRE_WICKERFOLK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Wildfire Wickerfolk: Haste
// Delirium — This creature gets +1/+1 and has trample as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDFIRE_WICKERFOLK,
        "Wildfire Wickerfolk",
        "{R}{G}",
        &["Scarecrow"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Haste])
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Trample)),
        },
    ))
}
