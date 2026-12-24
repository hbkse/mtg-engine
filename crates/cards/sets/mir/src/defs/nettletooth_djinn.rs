use crate::ids::NETTLETOOTH_DJINN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef};

// Nettletooth Djinn: At the beginning of your upkeep, this creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETTLETOOTH_DJINN,
        "Nettletooth Djinn",
        "{3}{G}",
        &["Djinn"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::damage(1, DamageTo::Players(PlayerRef::Controller)),
        )
        .with_text("At the beginning of your upkeep, this creature deals 1 damage to you."),
    )
}
