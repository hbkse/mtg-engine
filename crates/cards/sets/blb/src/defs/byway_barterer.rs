use crate::ids::BYWAY_BARTERER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Byway Barterer: Menace
// Whenever you expend 4, you may discard your hand. If you do, draw two cards. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BYWAY_BARTERER,
        "Byway Barterer",
        "{2}{R}",
        &["Raccoon", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::draw(2),
                ])),
            },
        )
        .with_text("Whenever you expend 4, you may discard your hand. If you do, draw two cards."),
    )
}
