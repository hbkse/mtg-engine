use crate::helpers::*;
use crate::ids::MAGISTRATES_SCEPTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Magistrate's Scepter: {4}, {T}: Put a charge counter on this artifact.
// {T}, Remove three charge counters from this artifact: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAGISTRATES_SCEPTER, "Magistrate's Scepter", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{4}, {T}: Put a charge counter on this artifact."),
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
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            )
            .with_text("{T}, Remove three charge counters from this artifact: Take an extra turn after this one."),
        )
}
