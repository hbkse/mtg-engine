use crate::helpers::*;
use crate::ids::SPORE_FLOWER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Spore Flower: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPORE_FLOWER, "Spore Flower", "{G}{G}", &["Fungus"], 0, 1)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("spore"), 1),
            )
            .with_text("At the beginning of your upkeep, put a spore counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("spore"),
                    count: 3,
                }],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                    combat: Some(true),
                    to: None,
                    to_player: None,
                    from: None,
                    amount: Default::default(),
                    then: None,
                })]),
            )
            .with_text("Remove three spore counters from this creature: Prevent all combat damage that would be dealt this turn."),
        )
}
