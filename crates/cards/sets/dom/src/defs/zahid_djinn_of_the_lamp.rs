use crate::helpers::*;
use crate::ids::ZAHID_DJINN_OF_THE_LAMP;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Zahid, Djinn of the Lamp: You may pay {3}{U} and tap an untapped artifact you control rather than pay this spell's mana cost.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAHID_DJINN_OF_THE_LAMP,
        "Zahid, Djinn of the Lamp",
        "{4}{U}{U}",
        &["Djinn"],
        5,
        6,
    )
    .legendary()
    // Rule 118.9.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{3}{U}"),
        condition: None,
        additional: vec![Cost::tap_matching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control()
                .tapped(false),
            1,
        )],
        spend_only_mana_from: None,
    })
    .with_keywords(&[Flying])
}
