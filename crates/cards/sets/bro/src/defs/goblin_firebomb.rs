use crate::helpers::*;
use crate::ids::GOBLIN_FIREBOMB;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goblin Firebomb: Flash. {7}, {T}, Sacrifice this artifact: Destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOBLIN_FIREBOMB, "Goblin Firebomb", "{1}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::permanent()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{7}, {T}, Sacrifice this artifact: Destroy target permanent."),
        )
}
