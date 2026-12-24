use crate::ids::AEON_ENGINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aeon Engine: This artifact enters tapped.
// {T}, Exile this artifact: Reverse the game's turn order. (For example, if play had proceeded clockwise around the table, it now goes counterclockwise.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AEON_ENGINE, "Aeon Engine", "{5}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::ExileThis],
                vec![],
                // The turn order of two players is the same reversed (the
                // ruling): nothing to do.
                Effect::seq(vec![]),
            )
            .with_text("{T}, Exile this artifact: Reverse the game's turn order."),
        )
}
