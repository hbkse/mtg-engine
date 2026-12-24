use crate::ids::SOUL_SUMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Soul Summons: Manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_SUMMONS, "Soul Summons", "{1}{W}")
        .spell(vec![], Effect::manifest_top(1))
}
