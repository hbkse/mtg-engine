use crate::ids::UNWELCOME_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Unwelcome Sprite: Flying
// Whenever you cast a spell during an opponent's turn, surveil 2. (Look at the top two cards of your library. You may put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNWELCOME_SPRITE,
        "Unwelcome Sprite",
        "{1}{U}",
        &["Faerie", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::casts(Who::You, ObjectFilter::spell())),
                condition: Condition::Not(Box::new(Condition::YourTurn)),
            },
            vec![],
            Effect::surveil(2),
        )
        .with_text("Whenever you cast a spell during an opponent's turn, surveil 2."),
    )
}
