use crate::helpers::*;
use crate::ids::ALPHA_BRAWL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alpha Brawl: Target creature an opponent controls deals damage equal to its power to each other creature that player controls, then each of those creatures deals damage equal to its power to that creature.
pub fn card() -> CardDefinition {
    // "Each other creature that player controls".
    let others = || {
        ObjectFilter::creature()
            .controlled_by_target_or_its_controller(0)
            .other_than_target(0)
    };
    CardDefinition::sorcery(ALPHA_BRAWL, "Alpha Brawl", "{6}{R}{R}").spell(
        vec![TargetSpec::object(opponents_creature())],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Each(others()),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
            Effect::ForEachObject {
                what: Objects::Matching(others()),
                effect: Box::new(Effect::DealDamage {
                    from: Objects::Affected,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::Affected,
                        what: Quantity::Power,
                    },
                }),
            },
        ]),
    )
}
