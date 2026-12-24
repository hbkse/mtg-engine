use crate::ids::TAMIYOS_JOURNAL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tamiyo's Journal: At the beginning of your upkeep, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {T}, Sacrifice three Clues: Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TAMIYOS_JOURNAL, "Tamiyo's Journal", "{5}")
        .legendary()
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::investigate())
                .with_text("At the beginning of your upkeep, investigate."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::sacrifice_permanents(
                        ObjectFilter::permanent().subtype("Clue").you_control(),
                        3,
                        vec![],
                    ),
                ],
                vec![],
                Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
            )
            .with_text("{T}, Sacrifice three Clues: Search your library for a card, put that card into your hand, then shuffle."),
        )
}
