use crate::helpers::*;
use crate::ids::ENT_DRAUGHT_BASIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ent-Draught Basin: {X}, {T}: Put a +1/+1 counter on target creature with power X. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENT_DRAUGHT_BASIN, "Ent-Draught Basin", "{2}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .min_power_amount(Amount::X)
                    .max_power_amount(Amount::X),
            )],
            plus_counter(0),
        )
        .with_text("{X}, {T}: Put a +1/+1 counter on target creature with power X. Activate only as a sorcery."),
    )
}
