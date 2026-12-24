use crate::helpers::*;
use crate::ids::BREAKER_OF_CREATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Breaker of Creation: When you cast this spell, you gain 1 life for each colorless permanent you control.
// Hexproof from each color
// Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREAKER_OF_CREATION,
        "Breaker of Creation",
        "{6}{C}{C}",
        &["Eldrazi"],
        8,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::permanent().you_control().colorless()),
            },
        )
        .with_text(
            "When you cast this spell, you gain 1 life for each colorless permanent you control.",
        ),
    )
    // Rule 702.11d: from each color is one filter, any color.
    .with_ability(Ability::HexproofFrom(
        Color::ALL
            .iter()
            .fold(ObjectFilter::in_zone(FilterZone::Any), |f, c| f.color(*c)),
    ))
    .with_ability(Ability::annihilator(2))
}
