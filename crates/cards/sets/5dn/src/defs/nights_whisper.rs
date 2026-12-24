use crate::helpers::*;
use crate::ids::NIGHTS_WHISPER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Night's Whisper: You draw two cards and lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIGHTS_WHISPER, "Night's Whisper", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
    )
}
