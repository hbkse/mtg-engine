use crate::helpers::*;
use crate::ids::SLAGDRILL_SCRAPPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Slagdrill Scrapper: {2}, {T}, Sacrifice another artifact or land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAGDRILL_SCRAPPER,
        "Slagdrill Scrapper",
        "{R}",
        &["Robot", "Scout"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Land])
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, {T}, Sacrifice another artifact or land: Draw a card."),
    )
}
