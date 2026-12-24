use crate::helpers::*;
use crate::ids::DISRUPTING_SCEPTER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Disrupting Scepter: {3}, {T}: Target player discards a card. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DISRUPTING_SCEPTER, "Disrupting Scepter", "{3}").with_ability(
        activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{3}, {T}: Target player discards a card. Activate only during your turn."),
    )
}
