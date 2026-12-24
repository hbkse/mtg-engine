use crate::helpers::*;
use crate::ids::PETRIFYING_MEDDLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Petrifying Meddler: Devoid (This card has no color.)
// When you cast this spell, tap up to one target creature and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PETRIFYING_MEDDLER,
        "Petrifying Meddler",
        "{4}{U}",
        &["Eldrazi"],
        4,
        5,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::creature().optional()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text(
            "When you cast this spell, tap up to one target creature and put a stun counter on it.",
        ),
    )
    .with_keywords(&[Keyword::Reach])
}
