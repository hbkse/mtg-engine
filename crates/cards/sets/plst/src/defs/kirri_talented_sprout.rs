use crate::ids::KIRRI_TALENTED_SPROUT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Kirri, Talented Sprout: Other Plants and Treefolk you control get +2/+0.
// At the beginning of each of your postcombat main phases, return target Plant, Treefolk, or land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let plant_or_treefolk = |filter: ObjectFilter| filter.subtype("Plant").subtype("Treefolk");
    CardDefinition::creature(
        KIRRI_TALENTED_SPROUT,
        "Kirri, Talented Sprout",
        "{1}{R}{G}{W}",
        &["Plant", "Druid"],
        0,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        plant_or_treefolk(ObjectFilter::permanent().you_control()).other(),
        2,
        0,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                    plant_or_treefolk(ObjectFilter::card_in_graveyard()),
                    ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                ]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("At the beginning of each of your postcombat main phases, return target Plant, Treefolk, or land card from your graveyard to your hand."),
    )
}
