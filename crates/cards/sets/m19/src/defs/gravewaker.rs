use crate::helpers::*;
use crate::ids::GRAVEWAKER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gravewaker: Flying (This creature can't be blocked except by creatures with flying or reach.)
// {5}{B}{B}: Return target creature card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEWAKER,
        "Gravewaker",
        "{4}{B}{B}",
        &["Bird", "Spirit"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{5}{B}{B}")],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        )
        .with_text(
            "{5}{B}{B}: Return target creature card from your graveyard to the battlefield tapped.",
        ),
    )
}
