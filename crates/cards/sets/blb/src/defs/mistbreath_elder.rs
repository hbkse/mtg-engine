use crate::helpers::*;
use crate::ids::MISTBREATH_ELDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Mistbreath Elder: At the beginning of your upkeep, return another creature you control to its owner's hand. If you do, put a +1/+1 counter on this creature. Otherwise, you may return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTBREATH_ELDER,
        "Mistbreath Elder",
        "{G}",
        &["Frog", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(mtg_engine_core::turn::Step::Upkeep, Who::You),
            vec![],
            Effect::seq(vec![
                // Mandatory when able (608.2d): the controller chooses the
                // creature, then it returns.
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control().other(), 1).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")).named("returned"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::named("returned"),
                        n: 1,
                    },
                    plus_one_counter_on(Objects::This),
                    Effect::Optional {
                        effect: Box::new(Effect::ReturnToHand(Objects::This)),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, return another creature you control to its owner's hand. If you do, put a +1/+1 counter on this creature. Otherwise, you may return this creature to its owner's hand."),
    )
}
