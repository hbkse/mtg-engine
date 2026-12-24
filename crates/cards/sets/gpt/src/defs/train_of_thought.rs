use crate::ids::TRAIN_OF_THOUGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Train of Thought: Replicate {1}{U} (When you cast this spell, copy it for each time you paid its replicate cost.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAIN_OF_THOUGHT, "Train of Thought", "{1}{U}")
        .with_ability(Ability::replicate("{1}{U}"))
        .spell(vec![], Effect::draw(1))
}
