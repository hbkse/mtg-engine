use crate::ids::FLEDGLING_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef};

// Fledgling Djinn: Flying
// At the beginning of your upkeep, this creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEDGLING_DJINN,
        "Fledgling Djinn",
        "{1}{B}",
        &["Djinn"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::damage(1, DamageTo::Players(PlayerRef::Controller)),
        )
        .with_text("At the beginning of your upkeep, this creature deals 1 damage to you."),
    )
}
