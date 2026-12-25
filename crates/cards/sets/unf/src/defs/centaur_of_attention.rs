use crate::helpers::*;
use crate::ids::CENTAUR_OF_ATTENTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Centaur of Attention: When this creature enters, roll five six-sided dice and store those results on it.
// At the beginning of combat on your turn, you may reroll any number of this creature's stored results.
// This creature gets +X/+X, where X is the greatest number of stored results on it of the same value.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::MostStoredResultsAlike,
    };
    CardDefinition::creature(CENTAUR_OF_ATTENTION, "Centaur of Attention", "{3}{G}{G}", &["Centaur", "Performer"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rule 706.8a.
                Effect::roll_dice(Amount::Fixed(5), 6).storing_results(),
            )
            .with_text("When this creature enters, roll five six-sided dice and store those results on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::RerollStoredResults,
            )
            .with_text("At the beginning of combat on your turn, you may reroll any number of this creature's stored results."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: x(),
            toughness: x(),
        }))
}
