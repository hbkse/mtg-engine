use crate::helpers::*;
use crate::ids::TWILIGHTS_CALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Twilight's Call: You may cast this spell as though it had flash if you pay {2} more to cast it.
// Each player returns all creature cards from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TWILIGHTS_CALL, "Twilight's Call", "{4}{B}{B}")
        .with_ability(Ability::FlashIfPaying(cost("{2}")))
        .spell(
            vec![],
            // All at once, each under its owner's control (the graveyard it is in).
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                ),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
}
