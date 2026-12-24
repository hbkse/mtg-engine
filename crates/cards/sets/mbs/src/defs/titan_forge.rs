use crate::helpers::*;
use crate::ids::TITAN_FORGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Titan Forge: {3}, {T}: Put a charge counter on this artifact.
// {T}, Remove three charge counters from this artifact: Create a 9/9 colorless Golem artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TITAN_FORGE, "Titan Forge", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{3}, {T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 3,
                    },
                ],
                vec![],
                Effect::create_tokens(token("mbs", token_ids::GOLEM_9_9_COLORLESS), 1),
            )
            .with_text("{T}, Remove three charge counters from this artifact: Create a 9/9 colorless Golem artifact creature token."),
        )
}
