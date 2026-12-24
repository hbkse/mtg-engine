use crate::helpers::*;
use crate::ids::COGNIVORE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Cognivore: Flying
// Cognivore's power and toughness are each equal to the number of instant cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COGNIVORE, "Cognivore", "{6}{U}{U}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Flying])
        .with_ability(power_and_toughness_are(count(
            ObjectFilter::card_in_graveyard().with_type(CardType::Instant),
        )))
}
