use crate::helpers::*;
use crate::ids::BLOODLINE_BIDDING;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Bloodline Bidding: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Choose a creature type. Return all creature cards of the chosen type from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOODLINE_BIDDING, "Bloodline Bidding", "{6}{B}{B}")
        .with_keywords(&[Convoke])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(creature_card_in_your_graveyard().chosen_type()),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
}
