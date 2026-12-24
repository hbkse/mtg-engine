use crate::helpers::*;
use crate::ids::HEROES_OF_THE_REVEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Heroes of the Revel: When this creature enters, create a 1/1 red Satyr creature token with "This token can't block."
// Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEROES_OF_THE_REVEL,
        "Heroes of the Revel",
        "{4}{R}",
        &["Satyr", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("thb", token_ids::SATYR_1_1_RED), 1))
            .with_text("When this creature enters, create a 1/1 red Satyr creature token with \"This token can't block.\""),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            pump_team(1, 0),
        )
        .with_text("Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn."),
    )
}
