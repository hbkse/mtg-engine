use crate::helpers::*;
use crate::ids::HERO_OF_THE_NYXBORN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hero of the Nyxborn: When this creature enters, create a 1/1 white Human Soldier creature token.
// Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_THE_NYXBORN,
        "Hero of the Nyxborn",
        "{1}{R}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("thb", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human Soldier creature token."),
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
