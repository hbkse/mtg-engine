use crate::helpers::*;
use crate::ids::DECODE_TRANSMISSIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Decode Transmissions: You draw two cards and lose 2 life.
// Void — If a nonland permanent left the battlefield this turn or a spell was warped this turn, instead you draw two cards and each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECODE_TRANSMISSIONS, "Decode Transmissions", "{2}{B}").spell(
        vec![],
        Effect::if_else(
            Condition::void(),
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::EachOpponent)]),
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
        ),
    )
}
