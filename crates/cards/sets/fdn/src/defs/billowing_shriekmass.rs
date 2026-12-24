use crate::helpers::*;
use crate::ids::BILLOWING_SHRIEKMASS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Billowing Shriekmass: Flying. When this creature enters, mill three cards. Threshold — This creature gets +2/+1 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILLOWING_SHRIEKMASS,
        "Billowing Shriekmass",
        "{3}{B}",
        &["Spirit"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_enters(Effect::Mill {
        player: PlayerRef::Controller,
        count: Amount::Fixed(3),
    }).with_text("When this creature enters, mill three cards. (Put the top three cards of your library into your graveyard.)"))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
}
