use crate::helpers::*;
use crate::ids::HECTEYES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Hecteyes: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HECTEYES, "Hecteyes", "{1}{B}", &["Ooze", "Horror"], 1, 1)
        .with_ability(
            Ability::when_enters(discard_for(1, PlayerRef::EachOpponent))
                .with_text("When this creature enters, each opponent discards a card."),
        )
}
