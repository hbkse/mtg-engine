use crate::helpers::*;
use crate::ids::THRABEN_DOOMSAYER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Thraben Doomsayer: {T}: Create a 1/1 white Human creature token.
// Fateful hour — As long as you have 5 or less life, other creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_DOOMSAYER,
        "Thraben Doomsayer",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("dka", token_ids::HUMAN_1_1_WHITE), 1),
        )
        .with_text("{T}: Create a 1/1 white Human creature token."),
    )
    .with_ability(Ability::as_long_as(
        fateful_hour(),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().other(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
