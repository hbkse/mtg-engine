use crate::helpers::*;
use crate::ids::MANGARAS_TOME;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mangara's Tome: When this artifact enters, search your library for five cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library.
// {2}: The next time you would draw a card this turn, instead put the top card of the exiled pile into its owner's hand.
pub fn card() -> CardDefinition {
    // Rule 406.3: nobody knows the order of the shuffled face-down pile, so its top card is any of those left in it, at random.
    CardDefinition::artifact(MANGARAS_TOME, "Mangara's Tome", "{5}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library(),
                    5,
                    CardDestination::ExileFaceDown,
                )
                .without_shuffle()
                .named("found"),
                Effect::ExileFaceDownWithSource(Objects::named("found")).named("pile"),
                Effect::ShufflePile(Objects::named("pile")),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]))
            .with_text("When this artifact enters, search your library for five cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::Draw {
                        who: Who::You,
                        condition: None,
                        already_drawn: 0,
                    },
                    instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(
                        Effect::seq(vec![
                            Effect::ChooseAtRandom {
                                among: Objects::Matching(
                                    ObjectFilter::card_in_exile().exiled_with_source(),
                                ),
                                filter: ObjectFilter::in_zone(FilterZone::Any),
                                count: 1,
                            }
                            .named("top"),
                            Effect::ReturnToHand(Objects::named("top")),
                        ]),
                    )))),
                })]),
            )
            .with_text("{2}: The next time you would draw a card this turn, instead put the top card of the exiled pile into its owner's hand."),
        )
}
