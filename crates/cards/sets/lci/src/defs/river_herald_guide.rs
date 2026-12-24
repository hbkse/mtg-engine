use crate::ids::RIVER_HERALD_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// River Herald Guide: Vigilance
// When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVER_HERALD_GUIDE,
        "River Herald Guide",
        "{2}{G}",
        &["Merfolk", "Scout"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::explore())
            .with_text("When this creature enters, it explores."),
    )
}
