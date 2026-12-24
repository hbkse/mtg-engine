use crate::helpers::*;
use crate::ids::THE_FINAL_DAYS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// The Final Days: Create two tapped 2/2 black Horror creature tokens. If this spell was cast from a graveyard, instead create X of those tokens, where X is the number of creature cards in your graveyard.
// Flashback {4}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let horrors = |count: Amount| Effect::CreateTokens {
        player: PlayerRef::Controller,
        token: Box::new(token("fin", token_ids::HORROR_2_2_BLACK)),
        count,
        tapped: true,
        counters: vec![],
        attached_to: None,
    };
    CardDefinition::sorcery(THE_FINAL_DAYS, "The Final Days", "{2}{B}{B}")
        .spell(
            vec![],
            // "Cast from a graveyard", not "cast with flashback".
            Effect::if_else(
                Condition::CastFromGraveyard,
                horrors(count(creature_card_in_your_graveyard())),
                horrors(Amount::Fixed(2)),
            ),
        )
        .with_ability(Ability::flashback("{4}{B}{B}"))
}
