use crate::helpers::*;
use crate::ids::PLASMA_JOCKEY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Plasma Jockey: Whenever this creature attacks, target creature an opponent controls can't block this turn.
// Blitz {2}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLASMA_JOCKEY,
        "Plasma Jockey",
        "{3}{R}",
        &["Lizard", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creatures())],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature attacks, target creature an opponent controls can't block this turn."),
    )
    .blitz("{2}{R}")
}
