use crate::helpers::*;
use crate::ids::SHRIEKHORN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shriekhorn: This artifact enters with three charge counters on it.
// {T}, Remove a charge counter from this artifact: Target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHRIEKHORN, "Shriekhorn", "{1}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            )
            .with_text(
                "{T}, Remove a charge counter from this artifact: Target player mills two cards.",
            ),
        )
}
