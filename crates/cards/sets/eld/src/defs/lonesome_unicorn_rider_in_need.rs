use crate::helpers::*;
use crate::ids::LONESOME_UNICORN_RIDER_IN_NEED;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lonesome Unicorn: Vigilance
// // Rider in Need: Create a 2/2 white Knight creature token with vigilance. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONESOME_UNICORN_RIDER_IN_NEED,
        "Lonesome Unicorn",
        "{4}{W}",
        &["Unicorn"],
        3,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_adventure(
        CardDefinition::sorcery(LONESOME_UNICORN_RIDER_IN_NEED, "Rider in Need", "{2}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("eld", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
            ),
    )
}
