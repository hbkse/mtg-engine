use crate::helpers::*;
use crate::ids::SELA_TAL_SHIAR_PARADOX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sela, Tal Shiar Paradox: Whenever Sela attacks, exile up to one target card from a graveyard.
// Whenever one or more cards leave your graveyard, create a tapped 2/2 black Romulan creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELA_TAL_SHIAR_PARADOX,
        "Sela, Tal Shiar Paradox",
        "{3}{B}",
        &["Romulan", "Human", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever Sela attacks, exile up to one target card from a graveyard."),
    )
    .with_ability(
        Ability::triggered(
            cards_leave_your_graveyard(),
            vec![],
            Effect::create_tokens(token("trk", token_ids::ROMULAN), 1).tokens_tapped(),
        )
        .with_text("Whenever one or more cards leave your graveyard, create a tapped 2/2 black Romulan creature token."),
    )
}
