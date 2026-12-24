use crate::helpers::*;
use crate::ids::MASKED_GORGON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Masked Gorgon: Green creatures and white creatures have protection from Gorgons.
// Threshold — This creature has protection from green and from white as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASKED_GORGON, "Masked Gorgon", "{4}{B}", &["Gorgon"], 5, 5)
        .with_ability(have(
            ObjectFilter::creature().with(Predicate::Color(vec![Color::Green, Color::White])),
            Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).subtype("Gorgon")),
        ))
        .with_ability(threshold_has(protection_from(Color::Green)))
        .with_ability(threshold_has(protection_from(Color::White)))
}
