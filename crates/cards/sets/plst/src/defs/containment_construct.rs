use crate::ids::CONTAINMENT_CONSTRUCT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Containment Construct: Whenever you discard a card, you may exile that card from your graveyard. If you do, you may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONTAINMENT_CONSTRUCT,
        "Containment Construct",
        "{2}",
        &["Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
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
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ])),
            },
        )
        .with_text("Whenever you discard a card, you may exile that card from your graveyard. If you do, you may play that card this turn."),
    )
}
