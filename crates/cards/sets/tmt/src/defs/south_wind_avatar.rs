use crate::helpers::*;
use crate::ids::SOUTH_WIND_AVATAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// South Wind Avatar: Deathtouch
// Whenever another creature you control dies, you gain life equal to its toughness.
// Whenever you gain life, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUTH_WIND_AVATAR,
        "South Wind Avatar",
        "{3}{B}",
        &["Snake", "Spirit", "Avatar"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            // Its toughness as it last existed.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text(
            "Whenever another creature you control dies, you gain life equal to its toughness.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever you gain life, each opponent loses 1 life."),
    )
}
