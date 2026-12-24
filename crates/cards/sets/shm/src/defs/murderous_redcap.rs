use crate::ids::MURDEROUS_REDCAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Murderous Redcap: When this creature enters, it deals damage equal to its power to any target.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURDEROUS_REDCAP,
        "Murderous Redcap",
        "{2}{B/R}{B/R}",
        &["Goblin", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            // Rule 608.2h: its power as it last existed if it has left.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature enters, it deals damage equal to its power to any target."),
    )
    .with_ability(Ability::persist())
}
