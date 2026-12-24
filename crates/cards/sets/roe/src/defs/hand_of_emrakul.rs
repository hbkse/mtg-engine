use crate::helpers::*;
use crate::ids::HAND_OF_EMRAKUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Hand of Emrakul: You may sacrifice four Eldrazi Spawn rather than pay this spell's mana cost.
// Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAND_OF_EMRAKUL,
        "Hand of Emrakul",
        "{9}",
        &["Eldrazi"],
        7,
        7,
    )
    // Rule 118.9: an alternative cost with no mana, only a sacrifice.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{0}"),
        condition: None,
        additional: vec![Cost::sacrifice_permanents(
            // "Eldrazi Spawn": both subtypes (several `subtype` calls would
            // mean "at least one of").
            ObjectFilter::permanent()
                .subtype("Eldrazi")
                .with(Predicate::Subtype(vec!["Spawn".to_string()]))
                .you_control(),
            4,
            vec![],
        )],
        spend_only_mana_from: None,
    })
    .with_ability(Ability::annihilator(1))
}
