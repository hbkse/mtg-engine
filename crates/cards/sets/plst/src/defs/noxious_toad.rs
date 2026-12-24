use crate::helpers::*;
use crate::ids::NOXIOUS_TOAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Noxious Toad: When this creature dies, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOXIOUS_TOAD, "Noxious Toad", "{2}{B}", &["Frog"], 1, 1).with_ability(
        Ability::when_dies(discard_for(1, PlayerRef::EachOpponent))
            .with_text("When this creature dies, each opponent discards a card."),
    )
}
