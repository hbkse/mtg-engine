use crate::ids::MINESHAFT_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mineshaft Spider: Reach
// When this creature enters, you may mill two cards. (You may put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINESHAFT_SPIDER,
        "Mineshaft Spider",
        "{3}{G}",
        &["Spider"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            }),
        })
        .with_text("When this creature enters, you may mill two cards."),
    )
}
