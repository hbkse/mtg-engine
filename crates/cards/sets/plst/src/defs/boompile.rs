use crate::helpers::*;
use crate::ids::BOOMPILE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Boompile: {T}: Flip a coin. If you win the flip, destroy all nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOOMPILE, "Boompile", "{4}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::flip_coin(
                Some(Effect::Destroy(Objects::Matching(nonland_permanent()))),
                None,
            ),
        )
        .with_text("{T}: Flip a coin. If you win the flip, destroy all nonland permanents."),
    )
}
