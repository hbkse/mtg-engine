use crate::ids::DEEPMUCK_DESPERADO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Deepmuck Desperado: Whenever you commit a crime, each opponent mills three cards. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPMUCK_DESPERADO,
        "Deepmuck Desperado",
        "{2}{U}",
        &["Homarid", "Mercenary"],
        2,
        4,
    )
    // Rule 700.13.
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(3),
            },
        )
        .with_text("Whenever you commit a crime, each opponent mills three cards. This ability triggers only once each turn."),
    )
}
