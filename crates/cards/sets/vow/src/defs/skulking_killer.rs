use crate::helpers::*;
use crate::ids::SKULKING_KILLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skulking Killer: When this creature enters, target creature an opponent controls gets -2/-2 until end of turn if that opponent controls no other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULKING_KILLER,
        "Skulking Killer",
        "{3}{B}",
        &["Vampire", "Assassin"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::when(
                Condition::AmountEquals {
                    // The target is the only creature that player controls.
                    amount: count(ObjectFilter::creature().controlled_by_target_or_its_controller(0)),
                    n: 1,
                },
                Effect::pump(0, -2, -2),
            ),
        )
        .with_text("When this creature enters, target creature an opponent controls gets -2/-2 until end of turn if that opponent controls no other creatures."),
    )
}
