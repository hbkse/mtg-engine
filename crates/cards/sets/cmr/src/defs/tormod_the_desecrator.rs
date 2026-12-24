use crate::helpers::*;
use crate::ids::TORMOD_THE_DESECRATOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tormod, the Desecrator: Whenever one or more cards leave your graveyard, create a tapped 2/2 black Zombie creature token.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORMOD_THE_DESECRATOR,
        "Tormod, the Desecrator",
        "{3}{B}",
        &["Zombie", "Wizard"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            cards_leave_your_graveyard(),
            vec![],
            Effect::create_tokens(token("cmr", token_ids::ZOMBIE_2_2_BLACK), 1).tokens_tapped(),
        )
        .with_text("Whenever one or more cards leave your graveyard, create a tapped 2/2 black Zombie creature token."),
    )
}
