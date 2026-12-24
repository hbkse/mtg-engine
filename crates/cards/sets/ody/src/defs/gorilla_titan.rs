use crate::helpers::*;
use crate::ids::GORILLA_TITAN;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Gorilla Titan: Trample
// This creature gets +4/+4 as long as there are no cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GORILLA_TITAN, "Gorilla Titan", "{3}{G}{G}", &["Ape"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(self_static(
            Condition::AmountEquals {
                amount: count(ObjectFilter::card_in_graveyard().you_own()),
                n: 0,
            },
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(4),
                toughness: Amount::Fixed(4),
            },
        ))
}
