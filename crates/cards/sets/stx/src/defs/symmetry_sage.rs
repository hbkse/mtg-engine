use crate::helpers::*;
use crate::ids::SYMMETRY_SAGE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Symmetry Sage: Flying
// Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature you control has base power 2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYMMETRY_SAGE,
        "Symmetry Sage",
        "{U}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::set_base_power(Objects::Target(0), Amount::Fixed(2), true),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature you control has base power 2 until end of turn."),
    )
}
