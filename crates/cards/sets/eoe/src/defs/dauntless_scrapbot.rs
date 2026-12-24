use crate::helpers::*;
use crate::ids::DAUNTLESS_SCRAPBOT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dauntless Scrapbot: When this creature enters, exile each opponent's graveyard. Create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_SCRAPBOT,
        "Dauntless Scrapbot",
        "{3}",
        &["Robot"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().opponent_controls(),
            )),
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        ]))
        .with_text(
            "When this creature enters, exile each opponent's graveyard. Create a Lander token.",
        ),
    )
}
