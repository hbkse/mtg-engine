use crate::ids::COLOSSAL_WHALE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Colossal Whale: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Whenever this creature attacks, you may exile target creature defending player controls until this creature leaves the battlefield. (That creature returns under its owner's control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSAL_WHALE,
        "Colossal Whale",
        "{5}{U}{U}",
        &["Whale"],
        5,
        5,
    )
    .with_keywords(&[Islandwalk])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                }),
            },
        )
        .with_text("Whenever this creature attacks, you may exile target creature defending player controls until this creature leaves the battlefield."),
    )
}
