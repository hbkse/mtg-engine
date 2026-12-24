use crate::helpers::*;
use crate::ids::QUICK_DRAW;
use mtg_engine_core::ability::Keyword::{DoubleStrike, FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quick Draw: Target creature you control gets +1/+1 and gains first strike until end of turn. Creatures target opponent controls lose first strike and double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUICK_DRAW, "Quick Draw", "{R}").spell(
        vec![TargetSpec::creature().you_control(), TargetSpec::opponent()],
        Effect::seq(vec![
            pump_and_grant(0, 1, 1, FirstStrike),
            // Rule 613.1f: an ability-removing effect on the creatures
            // they control as this resolves (611.2c).
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature().controlled_by_target(1)),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![FirstStrike, DoubleStrike],
                    ..Default::default()
                }),
            ),
        ]),
    )
}
