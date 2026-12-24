use crate::helpers::*;
use crate::ids::HISTORY_OF_BENALIA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// History of Benalia: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Create a 2/2 white Knight creature token with vigilance.
// III — Knights you control get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(HISTORY_OF_BENALIA, "History of Benalia", "{1}{W}{W}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::create_tokens(token("dom", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
            )
            .with_text("I, II — Create a 2/2 white Knight creature token with vigilance."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(
                        ObjectFilter::permanent().subtype("Knight").you_control(),
                    ),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("III — Knights you control get +2/+1 until end of turn."),
        )
}
