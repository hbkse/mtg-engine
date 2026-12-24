use crate::ids::FIELD_OF_DREAMS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Field of Dreams: Players play with the top card of their libraries revealed.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIELD_OF_DREAMS, "Field of Dreams", "{U}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::PlayWithTopCardRevealed),
        }))
}
