use crate::helpers::*;
use crate::ids::ELECTROSTATIC_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Electrostatic Bolt: Electrostatic Bolt deals 2 damage to target creature. If it's an artifact creature, Electrostatic Bolt deals 4 damage to it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELECTROSTATIC_BOLT, "Electrostatic Bolt", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::IfElse {
                condition: Box::new(Condition::Matches {
                    what: Objects::Target(0),
                    filter: artifact(),
                }),
                then: Box::new(Amount::Fixed(4)),
                otherwise: Box::new(Amount::Fixed(2)),
            },
        },
    )
}
