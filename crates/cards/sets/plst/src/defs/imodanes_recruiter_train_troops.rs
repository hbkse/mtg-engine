use crate::helpers::*;
use crate::ids::IMODANES_RECRUITER_TRAIN_TROOPS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Imodane's Recruiter: When this creature enters, creatures you control get +1/+0 and gain haste until end of turn.
// // Train Troops: Create two 2/2 white Knight creature tokens with vigilance. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMODANES_RECRUITER_TRAIN_TROOPS,
        "Imodane's Recruiter",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            pump_all(creatures_you_control(), Amount::Fixed(1)),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
        ]))
        .with_text("When this creature enters, creatures you control get +1/+0 and gain haste until end of turn."),
    )
    .with_adventure(
        CardDefinition::sorcery(IMODANES_RECRUITER_TRAIN_TROOPS, "Train Troops", "{4}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(
                    token("woe", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
                    2,
                ),
            ),
    )
}
