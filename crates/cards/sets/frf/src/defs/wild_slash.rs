use crate::helpers::*;
use crate::ids::WILD_SLASH;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wild Slash: Ferocious — If you control a creature with power 4 or greater, damage can't be prevented this turn.
// Wild Slash deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILD_SLASH, "Wild Slash", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::when(
                ferocious(),
                Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
            ),
            Effect::damage(2, 0),
        ]),
    )
}
