use crate::helpers::*;
use crate::ids::REVENGE_OF_THE_RATS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Revenge of the Rats: Create a tapped 1/1 black Rat creature token for each creature card in your graveyard. Flashback {2}{B}{B}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVENGE_OF_THE_RATS, "Revenge of the Rats", "{2}{B}{B}")
        .spell(
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fdn", token_ids::RAT_1_1_BLACK)),
                count: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(Creature)
                            .you_control(),
                    ),
                    what: Aggregate::Count,
                },
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_ability(Ability::flashback("{2}{B}{B}"))
}
