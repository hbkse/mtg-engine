use crate::helpers::*;
use crate::ids::FLAME_DISCHARGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flame Discharge: Flame Discharge deals X damage to target creature or planeswalker. If you controlled a modified creature as you cast this spell, it deals X plus 2 damage instead. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    let deals = |amount: Amount| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Target(0),
        amount,
    };
    CardDefinition::instant(FLAME_DISCHARGE, "Flame Discharge", "{X}{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        // Rule 601.2i: "as you cast this spell".
        Effect::if_else(
            Condition::WhenCast(Box::new(control_at_least(
                creatures_you_control().modified(true),
                1,
            ))),
            deals(Amount::Plus(Box::new(Amount::X), 2)),
            deals(Amount::X),
        ),
    )
}
