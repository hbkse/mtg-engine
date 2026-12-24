use crate::helpers::*;
use crate::ids::SUPPLY_CARAVAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Supply Caravan: When this creature enters, if you control a tapped creature, create a 1/1 white Warrior creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUPPLY_CARAVAN, "Supply Caravan", "{4}{W}", &["Camel"], 3, 5)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::AmountAtLeast {
                    amount: count(creatures_you_control().tapped(true)),
                    n: 1,
                },
                vec![],
                Effect::create_tokens(token("akh", token_ids::WARRIOR_1_1_WHITE_VIGILANCE), 1),
            )
            .with_text("When this creature enters, if you control a tapped creature, create a 1/1 white Warrior creature token with vigilance."),
        )
}
