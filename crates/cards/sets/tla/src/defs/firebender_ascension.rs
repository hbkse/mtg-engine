use crate::helpers::*;
use crate::ids::FIREBENDER_ASCENSION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Firebender Ascension: When this enchantment enters, create a 2/2 red Soldier creature token with firebending 1.
// Whenever a creature you control attacking causes a triggered ability of that creature to trigger, put a quest counter on this enchantment. Then if it has four or more quest counters on it, you may copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIREBENDER_ASCENSION, "Firebender Ascension", "{1}{R}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("tla", token_ids::SOLDIER_2_2_RED_FIREBENDING_1),
                1,
            ))
            .with_text("When this enchantment enters, create a 2/2 red Soldier creature token with firebending 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityTriggered)
                        .source(creatures_you_control())
                        .with(EventPredicate::CausedBy {
                            kind: EventKind::Attacked,
                            about_source: true,
                        }),
                ),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("quest"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("quest")),
                            },
                            n: 4,
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::CopyAbility { target: Objects::Triggering }),
                        },
                    ),
                ]),
            )
            .with_text("Whenever a creature you control attacking causes a triggered ability of that creature to trigger, put a quest counter on this enchantment. Then if it has four or more quest counters on it, you may copy that ability. You may choose new targets for the copy."),
        )
}
