use crate::helpers::*;
use crate::ids::PROFOUND_JOURNEY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Profound Journey: Return target permanent card from your graveyard to the battlefield.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROFOUND_JOURNEY, "Profound Journey", "{5}{W}{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_control(),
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
