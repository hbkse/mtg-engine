use crate::ids::AERIE_OUPHES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aerie Ouphes: Sacrifice this creature: It deals damage equal to its power to target creature with flying.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AERIE_OUPHES, "Aerie Ouphes", "{4}{G}", &["Ouphe"], 3, 3)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                // Rule 608.2h: its power as it last existed, not the returned
                // object's.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Sacrifice this creature: It deals damage equal to its power to target creature with flying."),
        )
        .with_ability(Ability::persist())
}
