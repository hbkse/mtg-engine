use crate::helpers::*;
use crate::ids::MARDU_HORDECHIEF;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mardu Hordechief: Raid — When this creature enters, if you attacked this turn, create a 1/1 white Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_HORDECHIEF,
        "Mardu Hordechief",
        "{2}{W}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(
        raid_etb(Effect::create_tokens(
            token("ktk", token_ids::WARRIOR_1_1_WHITE),
            1,
        ))
        .with_text("Raid — When this creature enters, if you attacked this turn, create a 1/1 white Warrior creature token."),
    )
}
