use crate::helpers::*;
use crate::ids::BADLANDS_REVIVAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Badlands Revival: Return up to one target creature card from your graveyard to the battlefield. Return up to one target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BADLANDS_REVIVAL, "Badlands Revival", "{3}{B}{G}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control(),
            )
            .optional(),
            TargetSpec::object(permanent_card(FilterZone::Graveyard).you_control())
                .optional()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::ReturnToHand(Objects::Target(1)),
        ]),
    )
}
