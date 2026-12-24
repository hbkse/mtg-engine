use crate::helpers::*;
use crate::ids::MAVERICK_THOPTERIST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Maverick Thopterist: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAVERICK_THOPTERIST,
        "Maverick Thopterist",
        "{3}{U}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(Ability::improvise())
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("aer", token_ids::THOPTER_1_1_COLORLESS),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying."),
    )
}
