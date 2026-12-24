use crate::helpers::*;
use crate::ids::TERRAVORE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Terravore: Trample
// Terravore's power and toughness are each equal to the number of land cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERRAVORE, "Terravore", "{1}{G}{G}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Trample])
        .with_ability(power_and_toughness_are(count(
            ObjectFilter::card_in_graveyard().with_type(CardType::Land),
        )))
}
