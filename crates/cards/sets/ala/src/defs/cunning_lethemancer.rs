use crate::ids::CUNNING_LETHEMANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Cunning Lethemancer: At the beginning of your upkeep, each player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUNNING_LETHEMANCER,
        "Cunning Lethemancer",
        "{2}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Ruling: every player chooses first, then all discard at once.
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("At the beginning of your upkeep, each player discards a card."),
    )
}
