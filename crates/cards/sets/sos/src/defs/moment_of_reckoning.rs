use crate::ids::MOMENT_OF_RECKONING;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Moment of Reckoning: Choose up to four. You may choose the same mode more than once.
// • Destroy target nonland permanent.
// • Return target nonland permanent card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        MOMENT_OF_RECKONING,
        "Moment of Reckoning",
        "{3}{W}{W}{B}{B}",
    )
    .modal_choose(
        4,
        true,
        vec![
            (
                vec![TargetSpec::object(ObjectFilter::permanent().not_type(Land))],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[Artifact, Creature, Enchantment, Planeswalker, Battle])
                        .not_type(Land)
                        .you_control(),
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
        ],
    )
    .choosing_at_least(1)
}
