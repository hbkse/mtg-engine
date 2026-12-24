use crate::helpers::*;
use crate::ids::IRONSOUL_ENFORCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ironsoul Enforcer: Whenever this creature or a commander you control attacks alone, return target artifact card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRONSOUL_ENFORCER,
        "Ironsoul Enforcer", "{4}{W}", &["Human", "Samurai"], 4, 4)
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::creature().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().commander(),
            ])),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Whenever this creature or a commander you control attacks alone, return target artifact card from your graveyard to the battlefield."),
    )
}
