use crate::ids::REVELATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Revelation: Players play with their hands revealed.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REVELATION, "Revelation", "{G}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::PlayWithHandRevealed),
        }))
}
