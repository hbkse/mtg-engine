use crate::helpers::*;
use crate::ids::VALGAVOTHS_FAITHFUL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Valgavoth's Faithful: {3}{B}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALGAVOTHS_FAITHFUL,
        "Valgavoth's Faithful",
        "{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{B}"), Cost::SacrificeThis],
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
        .with_text("{3}{B}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
