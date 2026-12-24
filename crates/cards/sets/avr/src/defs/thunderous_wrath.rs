use crate::ids::THUNDEROUS_WRATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thunderous Wrath: Thunderous Wrath deals 5 damage to any target.
// Miracle {R} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(THUNDEROUS_WRATH, "Thunderous Wrath", "{4}{R}{R}")
        .with_ability(Ability::miracle("{R}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(5, 0))
}
