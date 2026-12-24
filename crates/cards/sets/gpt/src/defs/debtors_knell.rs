use crate::ids::DEBTORS_KNELL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Debtors' Knell: ({W/B} can be paid with either {W} or {B}.)
// At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEBTORS_KNELL, "Debtors' Knell", "{4}{W/B}{W/B}{W/B}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                // Any player's graveyard.
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control."),
        )
}
