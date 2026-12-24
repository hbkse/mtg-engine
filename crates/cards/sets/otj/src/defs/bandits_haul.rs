use crate::helpers::*;
use crate::ids::BANDITS_HAUL;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Bandit's Haul: Whenever you commit a crime, put a loot counter on this artifact. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
// {T}: Add one mana of any color.
// {2}, {T}, Remove two loot counters from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BANDITS_HAUL, "Bandit's Haul", "{3}")
        // Rule 700.13.
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::commits_crime(Who::You),
                vec![],
                put_counters(Objects::This, named("loot"), 1),
            )
            .with_text("Whenever you commit a crime, put a loot counter on this artifact. This ability triggers only once each turn."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("loot"),
                        count: 2,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Remove two loot counters from this artifact: Draw a card."),
        )
}
