use crate::helpers::*;
use crate::ids::NAHIRI_STORM_OF_STONE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nahiri, Storm of Stone: During your turn, creatures you control have first strike and equip abilities you activate cost {1} less to activate.
// −X: Nahiri deals X damage to target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NAHIRI_STORM_OF_STONE,
        "Nahiri, Storm of Stone",
        "{2}{R/W}{R/W}",
        "Nahiri",
        6,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::EquipCostReduction {
            targeting: None,
            equipment: None,
            amount: 1,
        },
    ))
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("−X: Nahiri deals X damage to target tapped creature."),
    )
}
