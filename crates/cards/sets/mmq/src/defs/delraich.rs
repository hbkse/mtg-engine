use crate::ids::DELRAICH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Delraich: You may sacrifice three black creatures rather than pay this spell's mana cost.
// Trample
pub fn card() -> CardDefinition {
    let black_creature = || Cost::SacrificeMatching(ObjectFilter::creature().color(Color::Black));
    CardDefinition::creature(DELRAICH, "Delraich", "{6}{B}", &["Horror"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![black_creature(), black_creature(), black_creature()],
            spend_only_mana_from: None,
        })
}
