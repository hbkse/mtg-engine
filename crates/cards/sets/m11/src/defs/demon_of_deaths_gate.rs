use crate::ids::DEMON_OF_DEATHS_GATE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Demon of Death's Gate: You may pay 6 life and sacrifice three black
// creatures rather than pay this spell's mana cost. Flying, trample
pub fn card() -> CardDefinition {
    let sacrifice = || Cost::SacrificeMatching(ObjectFilter::creature().color(Color::Black));
    CardDefinition::creature(
        DEMON_OF_DEATHS_GATE,
        "Demon of Death's Gate",
        "{6}{B}{B}{B}",
        &["Demon"],
        9,
        9,
    )
    // Rule 118.9: an alternative cost with no mana in it.
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::default(),
        condition: None,
        additional: vec![Cost::PayLife(6), sacrifice(), sacrifice(), sacrifice()],
        spend_only_mana_from: None,
    })
    .with_keywords(&[Flying, Trample])
}
