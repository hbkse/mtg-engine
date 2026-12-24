use crate::helpers::*;
use crate::ids::SOARING_STONEGLIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Soaring Stoneglider: As an additional cost to cast this spell, exile two cards from your graveyard or pay {1}{W}.
// Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOARING_STONEGLIDER,
        "Soaring Stoneglider",
        "{2}{W}",
        &["Elephant", "Cleric"],
        4,
        3,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::AdditionalCost(Cost::ExileOrPay {
        filter: ObjectFilter::card_in_graveyard().you_control(),
        count: 2,
        mana: cost("{1}{W}"),
    }))
}
