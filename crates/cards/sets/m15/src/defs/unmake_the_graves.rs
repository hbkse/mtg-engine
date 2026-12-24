use crate::helpers::*;
use crate::ids::UNMAKE_THE_GRAVES;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unmake the Graves: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNMAKE_THE_GRAVES, "Unmake the Graves", "{4}{B}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
