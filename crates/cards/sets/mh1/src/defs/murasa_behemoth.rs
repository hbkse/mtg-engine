use crate::helpers::*;
use crate::ids::MURASA_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Murasa Behemoth: Trample
// This creature gets +3/+3 as long as there is a land card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURASA_BEHEMOTH,
        "Murasa Behemoth",
        "{4}{G}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Land),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
}
