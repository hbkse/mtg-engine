use crate::ids::RADSTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Radstorm: Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RADSTORM, "Radstorm", "{3}{U}")
        .with_ability(Ability::storm())
        .spell(vec![], Effect::Proliferate)
}
