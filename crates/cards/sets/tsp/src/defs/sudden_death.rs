use crate::ids::SUDDEN_DEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sudden Death: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_DEATH, "Sudden Death", "{1}{B}{B}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -4))
}
