use crate::helpers::*;
use crate::ids::AKKI_SCRAPCHOMPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Akki Scrapchomper: {1}{R}, {T}, Sacrifice an artifact or land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKKI_SCRAPCHOMPER,
        "Akki Scrapchomper",
        "{R}",
        &["Phyrexian", "Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Land])
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{R}, {T}, Sacrifice an artifact or land: Draw a card."),
    )
}
