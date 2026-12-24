use crate::helpers::*;
use crate::ids::PSYCHIC_THEFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Psychic Theft: Target player reveals their hand. You choose an instant or sorcery card from it and exile that card. You may cast that card for as long as it remains exiled. At the beginning of the next end step, if you haven't cast the card, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHIC_THEFT, "Psychic Theft", "{1}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("taken"),
                    filter: ObjectFilter::card_in_exile().among(Objects::named("taken")),
                },
                Effect::seq(vec![
                    Effect::MayPlay {
                        what: Objects::named("taken"),
                        choose: None,
                        free: false,
                        until: PlayUntil::WhileExiled,
                        cast_only: true,
                        terms: PlayTerms::default(),
                    },
                    // "If you haven't cast the card": once cast it's a new
                    // object (400.7), which this doesn't find.
                    at_next_end_step(Effect::ReturnToHand(Objects::named("taken"))),
                ]),
            ),
        ]),
    )
}
