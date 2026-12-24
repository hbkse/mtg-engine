use crate::helpers::*;
use crate::ids::SCARLET_SPIDER_KAINE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Scarlet Spider, Kaine: Menace (This creature can't be blocked except by two or more creatures.)
// When Scarlet Spider enters, you may discard a card. If you do, put a +1/+1 counter on him.
// Mayhem {B/R} (You may cast this card from your graveyard for {B/R} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARLET_SPIDER_KAINE,
        "Scarlet Spider, Kaine",
        "{B}{R}",
        &["Spider", "Human", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(plus_one_counter(Objects::This))),
            otherwise: None,
        })
        .with_text(
            "When Scarlet Spider enters, you may discard a card. If you do, put a +1/+1 counter on him.",
        ),
    )
    .with_ability(Ability::mayhem("{B/R}"))
}
