use crate::helpers::*;
use crate::ids::FOLK_MEDICINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Folk Medicine: You gain 1 life for each creature you control.
// Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOLK_MEDICINE, "Folk Medicine", "{2}{G}")
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control()),
            },
        )
        .with_ability(Ability::flashback("{1}{W}"))
}
