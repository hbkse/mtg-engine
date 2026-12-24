use crate::helpers::*;
use crate::ids::VINE_DRYAD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Vine Dryad: You may exile a green card from your hand rather than pay this spell's mana cost.
// Flash
// Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VINE_DRYAD, "Vine Dryad", "{3}{G}", &["Dryad"], 1, 3)
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::ExileMatching(
                ObjectFilter::card_in_hand().color(Color::Green),
            )],
            spend_only_mana_from: None,
        })
        .with_keywords(&[Keyword::Flash, Keyword::Forestwalk])
}
