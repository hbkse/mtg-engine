use crate::helpers::*;
use crate::ids::CAPTAIN_AMERICA_FIRST_AVENGER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Captain America, First Avenger: Throw ... — {3}, Unattach an Equipment from Captain America: He deals damage equal to that Equipment's mana value divided as you choose among one, two, or three targets.
// ... Catch — At the beginning of combat on your turn, attach up to one target Equipment you control to Captain America.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment");
    CardDefinition::creature(
        CAPTAIN_AMERICA_FIRST_AVENGER,
        "Captain America, First Avenger",
        "{R}{W}{U}",
        &["Human", "Soldier", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Unattach(equipment().attached_to_this())],
            // Rules 601.2d / 602.2b: divided as it's activated.
            vec![TargetSpec::any_target().divided_among_at_most(
                Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
                3,
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("Throw ... — {3}, Unattach an Equipment from Captain America: He deals damage equal to that Equipment's mana value divided as you choose among one, two, or three targets."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(equipment().you_control()).optional()],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::This,
            },
        )
        .with_text("... Catch — At the beginning of combat on your turn, attach up to one target Equipment you control to Captain America."),
    )
}
