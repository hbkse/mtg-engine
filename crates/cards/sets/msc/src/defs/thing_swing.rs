use crate::ids::THING_SWING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thing Swing: This spell costs {2} less to cast if it targets a Hero you control.
// Target creature you control deals damage equal to twice its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THING_SWING, "Thing Swing", "{3}{G}")
        // Rule 601.2f: determined with the chosen targets. The second is a
        // creature an opponent controls, so only the first can be yours.
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().subtype("Hero").you_control(),
            }),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls(),
            ],
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Scaled(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    }),
                    2,
                ),
            },
        )
}
