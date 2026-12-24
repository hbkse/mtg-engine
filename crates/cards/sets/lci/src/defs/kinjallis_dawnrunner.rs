use crate::ids::KINJALLIS_DAWNRUNNER;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kinjalli's Dawnrunner: Double strike
// When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINJALLIS_DAWNRUNNER,
        "Kinjalli's Dawnrunner",
        "{2}{W}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::when_enters(Effect::explore())
            .with_text("When this creature enters, it explores."),
    )
}
