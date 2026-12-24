use crate::helpers::*;
use crate::ids::RESTORATION_SEMINAR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Restoration Seminar: Return target nonland permanent card from your graveyard to the battlefield.
// Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a copy of it from exile without paying its mana cost at the beginning of each of your first main phases.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESTORATION_SEMINAR, "Restoration Seminar", "{5}{W}{W}")
        .with_subtypes(&["Lesson"])
        .with_keywords(&[Paradigm])
        .spell(
            vec![TargetSpec::object(
                nonland_permanent_card_in_your_graveyard(),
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
}
