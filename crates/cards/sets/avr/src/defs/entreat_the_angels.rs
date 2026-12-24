use crate::helpers::*;
use crate::ids::ENTREAT_THE_ANGELS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Entreat the Angels: Create X 4/4 white Angel creature tokens with flying.
// Miracle {X}{W}{W} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENTREAT_THE_ANGELS, "Entreat the Angels", "{X}{X}{W}{W}{W}")
        .with_ability(Ability::miracle("{X}{W}{W}"))
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("avr", token_ids::ANGEL_4_4_WHITE_FLYING),
                Amount::X,
            ),
        )
}
