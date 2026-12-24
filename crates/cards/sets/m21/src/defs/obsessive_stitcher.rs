use crate::helpers::*;
use crate::ids::OBSESSIVE_STITCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Obsessive Stitcher: {T}: Draw a card, then discard a card.
// {2}{U}{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSESSIVE_STITCHER,
        "Obsessive Stitcher",
        "{1}{U}{B}",
        &["Human", "Wizard"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], loot())
            .with_text("{T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{B}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("{2}{U}{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield."),
    )
}
