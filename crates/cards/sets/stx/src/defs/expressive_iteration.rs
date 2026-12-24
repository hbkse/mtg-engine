use crate::helpers::*;
use crate::ids::EXPRESSIVE_ITERATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Expressive Iteration: Look at the top three cards of your library. Put one of them into your hand, put one of them on the bottom of your library, and exile one of them. You may play the exiled card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPRESSIVE_ITERATION, "Expressive Iteration", "{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            // Rule 701.19 / 401.4: with fewer than three cards, what is
            // left of them goes on the bottom (there is nothing to exile).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_library().you_own()),
                    n: 2,
                },
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(2),
                        filter: ObjectFilter::card_in_library(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::BottomOfLibraryAnyOrder,
                        together: vec![],
                    }
                    .named("taken"),
                    Effect::MayPlay {
                        what: Objects::named("taken"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            ),
        ]),
    )
}
