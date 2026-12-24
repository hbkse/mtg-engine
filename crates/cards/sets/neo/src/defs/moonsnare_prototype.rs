use crate::helpers::*;
use crate::ids::MOONSNARE_PROTOTYPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Moonsnare Prototype: {T}, Tap an untapped artifact or creature you control: Add {C}.
// Channel — {4}{U}, Discard this card: The owner of target nonland permanent puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOONSNARE_PROTOTYPE, "Moonsnare Prototype", "{U}")
        .with_ability(Ability::mana_ability(
            vec![
                Cost::Tap,
                Cost::tap_matching(artifact_or_creature().you_control().tapped(false), 1),
            ],
            Effect::add_mana(ManaType::Colorless),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{U}"), Cost::DiscardThis],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: mtg_engine_core::effect::LibraryPosition::OwnerChooses,
                },
            )
            .with_text("Channel — {4}{U}, Discard this card: The owner of target nonland permanent puts it on their choice of the top or bottom of their library."),
        )
}
