use crate::helpers::*;
use crate::ids::GIXIAN_SKULLFLAYER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};

// Gixian Skullflayer: At the beginning of your upkeep, if there are three or more creature cards in your graveyard, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIXIAN_SKULLFLAYER,
        "Gixian Skullflayer",
        "{2}{B}",
        &["Phyrexian", "Human", "Assassin"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 3,
            },
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("At the beginning of your upkeep, if there are three or more creature cards in your graveyard, put a +1/+1 counter on this creature."),
    )
}
