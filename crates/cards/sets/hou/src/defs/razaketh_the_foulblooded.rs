use crate::helpers::*;
use crate::ids::RAZAKETH_THE_FOULBLOODED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Razaketh, the Foulblooded: Flying, trample
// Pay 2 life, Sacrifice another creature: Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAZAKETH_THE_FOULBLOODED, "Razaketh, the Foulblooded", "{5}{B}{B}{B}", &["Demon"], 8, 8).legendary().with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![
                Cost::PayLife(2),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        )
        .with_text("Pay 2 life, Sacrifice another creature: Search your library for a card, put that card into your hand, then shuffle."),
    )
}
