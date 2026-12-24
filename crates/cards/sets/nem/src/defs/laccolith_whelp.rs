use crate::ids::LACCOLITH_WHELP;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Laccolith Whelp: Whenever this creature becomes blocked, you may have it deal damage equal to its power to target creature. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LACCOLITH_WHELP, "Laccolith Whelp", "{R}", &["Beast"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            },
                        },
                        // Rule 510.1a.
                        Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                    ])),
                },
            )
            .with_text("Whenever this creature becomes blocked, you may have it deal damage equal to its power to target creature. If you do, this creature assigns no combat damage this turn."),
        )
}
