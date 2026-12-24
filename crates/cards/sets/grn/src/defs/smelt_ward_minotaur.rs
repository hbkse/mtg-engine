use crate::helpers::*;
use crate::ids::SMELT_WARD_MINOTAUR;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Smelt-Ward Minotaur: Whenever you cast an instant or sorcery spell, target creature an opponent controls can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMELT_WARD_MINOTAUR,
        "Smelt-Ward Minotaur",
        "{2}{R}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever you cast an instant or sorcery spell, target creature an opponent controls can't block this turn."),
    )
}
