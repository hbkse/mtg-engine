use crate::helpers::*;
use crate::ids::CANTIVORE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Cantivore: Vigilance
// Cantivore's power and toughness are each equal to the number of enchantment cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANTIVORE, "Cantivore", "{1}{W}{W}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(power_and_toughness_are(count(
            ObjectFilter::card_in_graveyard().with_type(CardType::Enchantment),
        )))
}
