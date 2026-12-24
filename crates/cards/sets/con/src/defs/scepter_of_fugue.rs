use crate::helpers::*;
use crate::ids::SCEPTER_OF_FUGUE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Scepter of Fugue: {1}{B}, {T}: Target player discards a card. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCEPTER_OF_FUGUE, "Scepter of Fugue", "{B}{B}").with_ability(
        activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{1}{B}, {T}: Target player discards a card. Activate only during your turn."),
    )
}
