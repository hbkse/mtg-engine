use crate::helpers::*;
use crate::ids::ANTHROPOLOGICAL_MISSION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Anthropological Mission: Whenever you cast a noncreature spell, put a quest counter on this enchantment. Draw a card. Then discard a card unless this enchantment has three or more quest counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANTHROPOLOGICAL_MISSION, "Anthropological Mission", "{2}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("quest"), 1),
                    Effect::draw(1),
                    Effect::if_else(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("quest")),
                            },
                            n: 3,
                        },
                        Effect::seq(vec![]),
                        discard(1),
                    ),
                ]),
            )
            .with_text("Whenever you cast a noncreature spell, put a quest counter on this enchantment. Draw a card. Then discard a card unless this enchantment has three or more quest counters on it."),
        )
}
