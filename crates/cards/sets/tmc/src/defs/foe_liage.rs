use crate::helpers::*;
use crate::ids::FOE_LIAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Foe-liage: Whenever a land enters during your turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOE_LIAGE, "Foe-liage", "{3}{G}", &["Plant", "Mutant"], 3, 3)
        .with_ability(
            Ability::triggered(
                // Any player's land.
                Trigger::While {
                    trigger: Box::new(Trigger::enters(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )),
                    condition: Condition::YourTurn,
                },
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text(
                "Whenever a land enters during your turn, put a +1/+1 counter on this creature.",
            ),
        )
}
