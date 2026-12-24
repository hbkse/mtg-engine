use crate::ids::WAKE_THE_REFLECTIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wake the Reflections: Populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAKE_THE_REFLECTIONS, "Wake the Reflections", "{W}")
        .spell(vec![], Effect::populate())
}
