use crate::ids::SILENT_SKIMMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Silent Skimmer: Devoid (This card has no color.)
// Flying
// Whenever this creature attacks, defending player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_SKIMMER,
        "Silent Skimmer",
        "{3}{B}",
        &["Eldrazi", "Drone"],
        0,
        4,
    )
    .devoid()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::DefendingPlayer,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever this creature attacks, defending player loses 2 life."),
    )
}
