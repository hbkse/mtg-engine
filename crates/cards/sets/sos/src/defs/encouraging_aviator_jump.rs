use crate::ids::ENCOURAGING_AVIATOR_JUMP;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Encouraging Aviator: Flying
// Whenever this creature attacks, it becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Jump: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENCOURAGING_AVIATOR_JUMP,
        "Encouraging Aviator",
        "{2}{U}",
        &["Bird", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::BecomePrepared(Objects::This))
            .with_text("Whenever this creature attacks, it becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::instant(ENCOURAGING_AVIATOR_JUMP, "Jump", "{U}").spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Flying),
        ),
    )
}
