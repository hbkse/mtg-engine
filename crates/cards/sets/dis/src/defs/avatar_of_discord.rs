use crate::ids::AVATAR_OF_DISCORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Avatar of Discord: ({B/R} can be paid with either {B} or {R}.)
// Flying
// When this creature enters, sacrifice it unless you discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_DISCORD,
        "Avatar of Discord",
        "{B/R}{B/R}{B/R}",
        &["Avatar"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 2 },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        })
        .with_text("When this creature enters, sacrifice it unless you discard two cards."),
    )
}
