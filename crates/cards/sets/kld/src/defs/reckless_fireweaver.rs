use crate::helpers::*;
use crate::ids::RECKLESS_FIREWEAVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Reckless Fireweaver: Whenever an artifact you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_FIREWEAVER,
        "Reckless Fireweaver",
        "{1}{R}",
        &["Human", "Artificer"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            each_opponent_damage(1),
        )
        .with_text("Whenever an artifact you control enters, this creature deals 1 damage to each opponent."),
    )
}
