use crate::ids::WEATHER_THE_STORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Weather the Storm: You gain 3 life.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WEATHER_THE_STORM, "Weather the Storm", "{1}{G}")
        .spell(vec![], Effect::gain_life(3))
        .with_ability(Ability::storm())
}
