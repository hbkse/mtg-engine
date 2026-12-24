use crate::helpers::*;
use crate::ids::GOBLIN_ENGINEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Engineer: When this creature enters, you may search your library for an artifact card, put it into your graveyard, then shuffle.
// {R}, {T}, Sacrifice an artifact: Return target artifact card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ENGINEER,
        "Goblin Engineer",
        "{1}{R}",
        &["Goblin", "Artificer"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Artifact),
                1,
                CardDestination::Graveyard,
            )),
        })
        .with_text("When this creature enters, you may search your library for an artifact card, put it into your graveyard, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Artifact)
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
        )
        .with_text("{R}, {T}, Sacrifice an artifact: Return target artifact card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
