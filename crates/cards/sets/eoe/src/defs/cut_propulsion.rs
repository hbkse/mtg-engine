use crate::ids::CUT_PROPULSION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cut Propulsion: Target creature deals damage to itself equal to its power. If that creature has flying, it deals twice that much damage to itself instead.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::Power,
    };
    CardDefinition::instant(CUT_PROPULSION, "Cut Propulsion", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Target(0),
            amount: Amount::IfElse {
                condition: Box::new(Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
                }),
                then: Box::new(Amount::Scaled(Box::new(power()), 2)),
                otherwise: Box::new(power()),
            },
        },
    )
}
