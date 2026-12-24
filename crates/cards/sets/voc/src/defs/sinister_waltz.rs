use crate::helpers::*;
use crate::ids::SINISTER_WALTZ;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sinister Waltz: Choose three target creature cards in your graveyard. Return two of them at random to the battlefield and put the other on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SINISTER_WALTZ, "Sinister Waltz", "{3}{B}{R}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::Fixed(3))],
        Effect::seq(vec![
            // The ruling: with one or two legal targets left, each is returned.
            Effect::ChooseAtRandom {
                among: Objects::EachTarget,
                filter: ObjectFilter::card_in_graveyard(),
                count: 2,
            }
            .named("chosen"),
            Effect::call(
                "other",
                Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .among(Objects::EachTarget)
                        .other_than(Objects::named("chosen")),
                ),
            ),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::PutIntoLibrary {
                what: Objects::named("other"),
                position: LibraryPosition::Bottom,
            },
        ]),
    )
}
