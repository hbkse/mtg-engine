use crate::ids::MOONSTONE_HARSH_MISTRESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Moonstone, Harsh Mistress: Flying
// Whenever you discard a card, you may exile that card from your graveyard. If you do, until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONSTONE_HARSH_MISTRESS,
        "Moonstone, Harsh Mistress",
        "{3}{B}",
        &["Human", "Doctor", "Villain"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().with(Predicate::Is(Objects::Triggering)),
                    )).named("exiled"),
                    // "If you do": only a card exiled this way.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ])),
            },
        )
        .with_text("Whenever you discard a card, you may exile that card from your graveyard. If you do, until the end of your next turn, you may play that card."),
    )
}
