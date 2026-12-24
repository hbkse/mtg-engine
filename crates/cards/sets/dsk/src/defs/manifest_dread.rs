use crate::ids::MANIFEST_DREAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Manifest Dread: Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANIFEST_DREAD, "Manifest Dread", "{1}{G}")
        .spell(vec![], Effect::manifest_dread())
}
