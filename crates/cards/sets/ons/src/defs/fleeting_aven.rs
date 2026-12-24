use crate::ids::FLEETING_AVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Fleeting Aven: Flying
// Whenever a player cycles a card, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEETING_AVEN,
        "Fleeting Aven",
        "{1}{U}{U}",
        &["Bird", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Cycled)),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Whenever a player cycles a card, return this creature to its owner's hand."),
    )
}
