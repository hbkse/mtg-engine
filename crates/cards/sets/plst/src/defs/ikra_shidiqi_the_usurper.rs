use crate::helpers::*;
use crate::ids::IKRA_SHIDIQI_THE_USURPER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Ikra Shidiqi, the Usurper: Menace
// Whenever a creature you control deals combat damage to a player, you gain life equal to that creature's toughness.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IKRA_SHIDIQI_THE_USURPER,
        "Ikra Shidiqi, the Usurper",
        "{3}{B}{G}",
        &["Snake", "Wizard"],
        3,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text(
            "Whenever a creature you control deals combat damage to a player, you gain life equal to that creature's toughness.",
        ),
    )
}
