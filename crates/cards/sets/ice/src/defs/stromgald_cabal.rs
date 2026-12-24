use crate::ids::STROMGALD_CABAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stromgald Cabal: {T}, Pay 1 life: Counter target white spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMGALD_CABAL,
        "Stromgald Cabal",
        "{1}{B}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLife(1)],
            vec![TargetSpec::object(
                ObjectFilter::spell().color(Color::White),
            )],
            Effect::counter(0),
        )
        .with_text("{T}, Pay 1 life: Counter target white spell."),
    )
}
