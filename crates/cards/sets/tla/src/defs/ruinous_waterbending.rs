use crate::ids::RUINOUS_WATERBENDING;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Ruinous Waterbending: As an additional cost to cast this spell, you may waterbend {4}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// All creatures get -2/-2 until end of turn. If this spell's additional cost was paid, whenever a creature dies this turn, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUINOUS_WATERBENDING, "Ruinous Waterbending", "{1}{B}{B}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::OptionalAdditionalCost(Cost::waterbend("{4}")))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature()),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(-2),
                },
                // Rule 603.7b: a delayed triggered ability that triggers
                // each time a creature dies, until the turn ends.
                Effect::when(
                    Condition::AdditionalCostPaid,
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                            ObjectFilter::creature(),
                        ))),
                        Effect::gain_life(1),
                    ),
                ),
            ]),
        )
}
