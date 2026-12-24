use crate::helpers::*;
use crate::ids::NORNS_WELLSPRING;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Norn's Wellspring: Whenever a creature you control dies, scry 1 and put an oil counter on this artifact.
// {1}, {T}, Remove two oil counters from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NORNS_WELLSPRING, "Norn's Wellspring", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                Effect::seq(vec![
                    Effect::scry(1),
                    put_counters(Objects::This, oil(), 1),
                ]),
            )
            .with_text("Whenever a creature you control dies, scry 1 and put an oil counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: oil(),
                        count: 2,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Remove two oil counters from this artifact: Draw a card."),
        )
}
