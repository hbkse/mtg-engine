use crate::helpers::*;
use crate::ids::BEHOLD_THE_SINISTER_SIX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{TargetSpec, Together};

// Behold the Sinister Six!: Return up to six target creature cards with different names from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BEHOLD_THE_SINISTER_SIX,
        "Behold the Sinister Six!",
        "{6}{B}",
    )
    .spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard())
                .up_to(Amount::Fixed(6))
                .together(Together::DifferentNames),
        ],
        Effect::PutOntoBattlefield {
            what: Objects::EachTarget,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
