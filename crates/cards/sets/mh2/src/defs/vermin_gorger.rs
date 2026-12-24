use crate::helpers::*;
use crate::ids::VERMIN_GORGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vermin Gorger: {T}, Sacrifice another creature: Each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VERMIN_GORGER, "Vermin Gorger", "{1}{B}", &["Vampire"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature().you_control().other()),
                ],
                vec![],
                drain(2),
            )
            .with_text(
                "{T}, Sacrifice another creature: Each opponent loses 2 life and you gain 2 life.",
            ),
        )
}
