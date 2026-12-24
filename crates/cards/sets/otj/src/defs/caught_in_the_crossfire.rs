use crate::helpers::*;
use crate::ids::CAUGHT_IN_THE_CROSSFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Caught in the Crossfire: Spree (Choose one or more additional costs.)
// + {1} — Caught in the Crossfire deals 2 damage to each outlaw creature. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// + {1} — Caught in the Crossfire deals 2 damage to each non-outlaw creature.
pub fn card() -> CardDefinition {
    let damage_to_each = |filter: ObjectFilter| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(filter),
        amount: Amount::Fixed(2),
    };
    CardDefinition::instant(CAUGHT_IN_THE_CROSSFIRE, "Caught in the Crossfire", "{R}{R}").spree(
        vec![
            (
                "{1}",
                vec![],
                damage_to_each(ObjectFilter::creature().with(outlaw())),
            ),
            (
                "{1}",
                vec![],
                damage_to_each(ObjectFilter::creature().with(Predicate::Not(Box::new(outlaw())))),
            ),
        ],
    )
}
