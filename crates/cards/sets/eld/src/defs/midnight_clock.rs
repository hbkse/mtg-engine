use crate::helpers::*;
use crate::ids::MIDNIGHT_CLOCK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Midnight Clock: {T}: Add {U}.
// {2}{U}: Put an hour counter on this artifact.
// At the beginning of each upkeep, put an hour counter on this artifact.
// When the twelfth hour counter is put on this artifact, shuffle your hand and graveyard into your library, then draw seven cards. Exile this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIDNIGHT_CLOCK, "Midnight Clock", "{2}{U}")
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}")],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("hour"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{2}{U}: Put an hour counter on this artifact."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("hour"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each upkeep, put an hour counter on this artifact."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("hour"), 12),
                vec![],
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                            vec![
                                ObjectFilter::card_in_hand().owned_by(ControllerFilter::You),
                                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::You),
                            ],
                        )),
                        position: LibraryPosition::Shuffled,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(7),
                    },
                    Effect::exile(Objects::This),
                ]),
            )
            .with_text("When the twelfth hour counter is put on this artifact, shuffle your hand and graveyard into your library, then draw seven cards. Exile this artifact."),
        )
}
