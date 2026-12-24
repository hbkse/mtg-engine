use crate::helpers::*;
use crate::ids::CONQUEST_MISSION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Conquest Mission: Whenever a nontoken artifact you control enters, put a quest counter on this enchantment. Create a 1/1 colorless Borg artifact creature token. If this enchantment has six or more quest counters on it, create two of those tokens instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONQUEST_MISSION, "Conquest Mission", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .token(false),
            ),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("quest"), 1),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("quest")),
                        },
                        n: 6,
                    },
                    Effect::create_tokens(token("trk", token_ids::BORG), 2),
                    Effect::create_tokens(token("trk", token_ids::BORG), 1),
                ),
            ]),
        )
        .with_text("Whenever a nontoken artifact you control enters, put a quest counter on this enchantment. Create a 1/1 colorless Borg artifact creature token. If this enchantment has six or more quest counters on it, create two of those tokens instead."),
    )
}
