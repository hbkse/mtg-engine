use crate::helpers::*;
use crate::ids::BITE_DOWN_ON_CRIME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Bite Down on Crime: As an additional cost to cast this spell, you may collect evidence 6. This spell costs {2} less to cast if evidence was collected. (To collect evidence 6, exile cards with total mana value 6 or greater from your graveyard.)
// Target creature you control gets +2/+0 until end of turn. It deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BITE_DOWN_ON_CRIME, "Bite Down on Crime", "{3}{G}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
        // Rules 601.2b / 601.2f: the reduction sees the optional cost
        // announced.
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::AdditionalCostPaid),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creatures()),
            ],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                deals_its(0, 1, Quantity::Power),
            ]),
        )
}
