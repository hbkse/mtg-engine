use crate::ids::BURGLAR_RAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Burglar Rat: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BURGLAR_RAT, "Burglar Rat", "{1}{B}", &["Rat"], 1, 1).with_ability(
        Ability::when_enters(Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
        })
        .with_text("When this creature enters, each opponent discards a card."),
    )
}
