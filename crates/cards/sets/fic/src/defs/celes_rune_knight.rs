use crate::helpers::*;
use crate::ids::CELES_RUNE_KNIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Celes, Rune Knight: When Celes enters, discard any number of cards, then draw that many cards plus one.
// Whenever one or more other creatures you control enter, if one or more of them entered from a graveyard or was cast from a graveyard, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    // "If one or more of them entered from a graveyard or was cast from a
    // graveyard": neither can change once they've entered.
    let from_a_graveyard = ObjectFilter::creature().any_of(vec![
        ObjectFilter::creature().events_this_turn(
            EventFilter::new(EventKind::Entered).from(FilterZone::Graveyard),
            EventRole::Object,
        ),
        ObjectFilter::creature().cast_from(FilterZone::Graveyard),
    ]);
    CardDefinition::creature(CELES_RUNE_KNIGHT, "Celes, Rune Knight", "{1}{R}{W}{B}", &["Human", "Wizard", "Knight"], 4, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: None,
                }
                .named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Plus(Box::new(Amount::named("discarded")), 1),
                },
            ]))
            .with_text("When Celes enters, discard any number of cards, then draw that many cards plus one."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::enters(from_a_graveyard.you_control().other())),
                vec![],
                plus_one_counter(Objects::Matching(creatures_you_control())),
            )
            .with_text("Whenever one or more other creatures you control enter, if one or more of them entered from a graveyard or was cast from a graveyard, put a +1/+1 counter on each creature you control."),
        )
}
