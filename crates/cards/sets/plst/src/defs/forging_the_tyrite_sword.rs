use crate::helpers::*;
use crate::ids::FORGING_THE_TYRITE_SWORD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Forging the Tyrite Sword: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Create a Treasure token.
// III — Search your library for a card named Halvar, God of Battle or an Equipment card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::saga(FORGING_THE_TYRITE_SWORD, "Forging the Tyrite Sword", "{1}{R}{W}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::create_tokens(token("khm", token_ids::TREASURE), 1),
            )
            .with_text("I, II — Create a Treasure token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::card_in_library().named("Halvar, God of Battle"),
                        ObjectFilter::card_in_library().subtype("Equipment"),
                    ]),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("III — Search your library for a card named Halvar, God of Battle or an Equipment card, reveal it, put it into your hand, then shuffle."),
        )
}
