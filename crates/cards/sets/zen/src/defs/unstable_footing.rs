use crate::ids::UNSTABLE_FOOTING;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unstable Footing: Kicker {3}{R} (You may pay an additional {3}{R} as you cast this spell.)
// Damage can't be prevented this turn. If this spell was kicked, it deals 5 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNSTABLE_FOOTING, "Unstable Footing", "{R}")
        .with_ability(Ability::kicker("{3}{R}"))
        .spell(
            vec![TargetSpec::player_or_planeswalker().if_kicked()],
            Effect::seq(vec![
                Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
                Effect::when(Condition::Kicked, Effect::damage(5, 0)),
            ]),
        )
}
