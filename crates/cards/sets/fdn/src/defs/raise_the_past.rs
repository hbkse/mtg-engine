use crate::helpers::*;
use crate::ids::RAISE_THE_PAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Raise the Past: Return all creature cards with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAISE_THE_PAST, "Raise the Past", "{2}{W}{W}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(creature_card_in_your_graveyard().max_mana_value(2)),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
