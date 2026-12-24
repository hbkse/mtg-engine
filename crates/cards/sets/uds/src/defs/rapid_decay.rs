use crate::helpers::*;
use crate::ids::RAPID_DECAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rapid Decay: Exile up to three target cards from a single graveyard.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAPID_DECAY, "Rapid Decay", "{1}{B}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            up_to_three_from_one_graveyard(),
            Effect::exile(Objects::EachTarget),
        )
}
