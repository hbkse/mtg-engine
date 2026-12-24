use crate::ids::ASTRAL_STEEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Astral Steel: Target creature gets +1/+2 until end of turn.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASTRAL_STEEL, "Astral Steel", "{2}{W}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 1, 2))
        .with_ability(Ability::storm())
}
