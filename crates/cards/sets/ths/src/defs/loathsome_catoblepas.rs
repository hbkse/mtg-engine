use crate::helpers::*;
use crate::ids::LOATHSOME_CATOBLEPAS;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Loathsome Catoblepas: {2}{G}: This creature must be blocked this turn if able.
// When this creature dies, target creature an opponent controls gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOATHSOME_CATOBLEPAS,
        "Loathsome Catoblepas",
        "{5}{B}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::must_be_blocked_if_able()),
        )
        .with_text("{2}{G}: This creature must be blocked this turn if able."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::pump(0, -3, -3),
        )
        .with_text("When this creature dies, target creature an opponent controls gets -3/-3 until end of turn."),
    )
}
