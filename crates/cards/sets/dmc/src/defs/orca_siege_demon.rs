use crate::helpers::*;
use crate::ids::ORCA_SIEGE_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orca, Siege Demon: Trample
// Whenever another creature dies, put a +1/+1 counter on Orca.
// When Orca dies, it deals damage equal to its power divided as you choose among any number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORCA_SIEGE_DEMON, "Orca, Siege Demon", "{5}{B}{R}", &["Demon"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().other()),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever another creature dies, put a +1/+1 counter on Orca."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                // Rule 601.2d: the division is announced with the targets.
                vec![TargetSpec::any_target().any_number().divided_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                })],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            )
            .with_text("When Orca dies, it deals damage equal to its power divided as you choose among any number of targets."),
        )
}
