use crate::helpers::*;
use crate::ids::RESISTANCE_IS_FUTILE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Resistance Is Futile: Choose one —
// • Destroy target nonartifact creature.
// • Return target artifact creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESISTANCE_IS_FUTILE, "Resistance Is Futile", "{1}{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().not_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ),
    ])
}
