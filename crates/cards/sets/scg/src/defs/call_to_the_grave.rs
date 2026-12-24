use crate::helpers::*;
use crate::ids::CALL_TO_THE_GRAVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Call to the Grave: At the beginning of each player's upkeep, that player sacrifices a non-Zombie creature of their choice.
// At the beginning of the end step, if no creatures are on the battlefield, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CALL_TO_THE_GRAVE, "Call to the Grave", "{4}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::creature().not_subtype("Zombie"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's upkeep, that player sacrifices a non-Zombie creature of their choice."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::creature()),
                    n: 1,
                })),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of the end step, if no creatures are on the battlefield, sacrifice this enchantment."),
        )
}
