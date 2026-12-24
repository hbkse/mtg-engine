use crate::ids::FOLLOW_THE_BODIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Follow the Bodies: Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard from the battlefield this turn.)
// Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOLLOW_THE_BODIES, "Follow the Bodies", "{2}{U}")
        .with_ability(Ability::gravestorm())
        .spell(vec![], Effect::investigate())
}
