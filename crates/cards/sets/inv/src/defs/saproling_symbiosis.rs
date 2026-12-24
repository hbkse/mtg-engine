use crate::helpers::*;
use crate::ids::SAPROLING_SYMBIOSIS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Saproling Symbiosis: You may cast this spell as though it had flash if you pay {2} more to cast it.
// Create a 1/1 green Saproling creature token for each creature you control.
pub fn card() -> CardDefinition {
    // Invasion has no token set; the Saproling shows Dominaria United's.
    CardDefinition::sorcery(SAPROLING_SYMBIOSIS, "Saproling Symbiosis", "{3}{G}")
        .with_ability(Ability::FlashIfPaying(cost("{2}")))
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("dmu", token_ids::SAPROLING),
                Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::Count,
                },
            ),
        )
}
