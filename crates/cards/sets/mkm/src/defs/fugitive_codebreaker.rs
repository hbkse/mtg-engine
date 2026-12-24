use crate::helpers::*;
use crate::ids::FUGITIVE_CODEBREAKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Fugitive Codebreaker: Prowess, haste
// Disguise {5}{R}. This cost is reduced by {1} for each instant and sorcery card in your graveyard. (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, discard your hand, then draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUGITIVE_CODEBREAKER,
        "Fugitive Codebreaker",
        "{1}{R}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::prowess())
    .with_keywords(&[Haste])
    // Rule 118.7a.
    .with_ability(Ability::disguise_costs_less(
        "{5}{R}",
        count(instant_or_sorcery_in_your_graveyard()),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::Sequence(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(3),
            ]),
        )
        .with_text(
            "When this creature is turned face up, discard your hand, then draw three cards.",
        ),
    )
}
