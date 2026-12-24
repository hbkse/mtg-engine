use crate::ids::SUDDEN_SHOCK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sudden Shock: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Sudden Shock deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_SHOCK, "Sudden Shock", "{1}{R}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
