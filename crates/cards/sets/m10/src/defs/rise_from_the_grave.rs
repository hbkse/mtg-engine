use crate::ids::RISE_FROM_THE_GRAVE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rise from the Grave: Put target creature card from a graveyard onto the battlefield under your control. That creature is a black Zombie in addition to its other colors and types.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_FROM_THE_GRAVE, "Rise from the Grave", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            // Rule 611.2e: it's a black Zombie as it enters.
            Effect::EntersWith {
                what: Objects::Target(0),
                changes: CharacteristicChanges {
                    add_colors: vec![Color::Black],
                    add_subtypes: vec!["Zombie".into()],
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
