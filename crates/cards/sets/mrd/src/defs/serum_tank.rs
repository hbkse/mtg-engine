use crate::helpers::*;
use crate::ids::SERUM_TANK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Serum Tank: Whenever this artifact or another artifact enters, put a charge counter on this artifact.
// {3}, {T}, Remove a charge counter from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SERUM_TANK, "Serum Tank", "{3}")
.with_ability(Ability::triggered(Trigger::enters(this_or(artifact())), vec![], put_counters(Objects::This, named("charge"), 1)).with_text("Whenever this artifact or another artifact enters, put a charge counter on this artifact."))
.with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{3}, {T}, Remove a charge counter from this artifact: Draw a card."),
        )
}
