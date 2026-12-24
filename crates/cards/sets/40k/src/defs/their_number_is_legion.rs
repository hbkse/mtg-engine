use crate::helpers::*;
use crate::ids::THEIR_NUMBER_IS_LEGION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Their Number Is Legion: Create X tapped 2/2 black Necron Warrior artifact creature tokens, then you gain life equal to the number of artifacts you control. Exile Their Number Is Legion.
// You may cast this card from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        THEIR_NUMBER_IS_LEGION,
        "Their Number Is Legion",
        "{X}{B}{B}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("40k", token_ids::NECRON_WARRIOR),
                Amount::X,
            )
            .tokens_tapped(),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: artifacts_you_control(),
            },
            Effect::exile(Objects::This),
        ]),
    )
    .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard))
}
