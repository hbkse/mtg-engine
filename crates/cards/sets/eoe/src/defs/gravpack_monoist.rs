use crate::helpers::*;
use crate::ids::GRAVPACK_MONOIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Gravpack Monoist: Flying
// When this creature dies, create a tapped 2/2 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVPACK_MONOIST,
        "Gravpack Monoist",
        "{2}{B}",
        &["Human", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_dies(Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("eoe", token_ids::ROBOT_2_2_COLORLESS)),
            count: Amount::Fixed(1),
            tapped: true,
            counters: vec![],
            attached_to: None,
        })
        .with_text(
            "When this creature dies, create a tapped 2/2 colorless Robot artifact creature token.",
        ),
    )
}
