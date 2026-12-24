use crate::helpers::*;
use crate::ids::ULTIMECIA_TEMPORAL_THREAT;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ultimecia, Temporal Threat: When Ultimecia enters, tap all creatures your opponents control.
// Whenever a creature you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTIMECIA_TEMPORAL_THREAT,
        "Ultimecia, Temporal Threat",
        "{4}{U}{U}",
        &["Human", "Warlock"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Matching(opponents_creature())))
            .with_text("When Ultimecia enters, tap all creatures your opponents control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, draw a card."),
    )
}
