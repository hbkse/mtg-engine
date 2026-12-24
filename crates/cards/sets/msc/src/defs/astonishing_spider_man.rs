use crate::ids::ASTONISHING_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Astonishing Spider-Man: Reach
// Whenever Astonishing Spider-Man attacks, you may discard your hand. If you do, draw a card for each card you've discarded this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASTONISHING_SPIDER_MAN,
        "Astonishing Spider-Man",
        "{2}{U/R}{U/R}",
        &["Spider", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_attacks(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::cards_discarded_this_turn(),
                },
            ])),
        })
        .with_text("Whenever Astonishing Spider-Man attacks, you may discard your hand. If you do, draw a card for each card you've discarded this turn."),
    )
}
