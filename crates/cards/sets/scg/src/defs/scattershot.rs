use crate::ids::SCATTERSHOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scattershot: Scattershot deals 1 damage to target creature.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCATTERSHOT, "Scattershot", "{2}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
        .with_ability(Ability::storm())
}
