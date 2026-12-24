use crate::helpers::*;
use crate::ids::KASTRAL_THE_WINDCRESTED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kastral, the Windcrested: Flying
// Whenever one or more Birds you control deal combat damage to a player, choose one —
// • You may put a Bird creature card from your hand or graveyard onto the battlefield with a finality counter on it.
// • Put a +1/+1 counter on each Bird you control.
// • Draw a card.
pub fn card() -> CardDefinition {
    let birds = || ObjectFilter::creature().subtype("Bird").you_control();
    CardDefinition::creature(
        KASTRAL_THE_WINDCRESTED,
        "Kastral, the Windcrested",
        "{3}{W}{U}",
        &["Bird", "Scout"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(birds())
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandAndGraveyard,
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .subtype("Bird"),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Stay,
                            rest: RestDestination::Stay,
                            together: vec![],
                        }.named("taken"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("taken"),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                        },
                    ]),
                ),
                (vec![], plus_one_counter(Objects::Matching(birds()))),
                (vec![], Effect::draw(1)),
            ],
            false,
        )
        .with_text("Whenever one or more Birds you control deal combat damage to a player, choose one —\n• You may put a Bird creature card from your hand or graveyard onto the battlefield with a finality counter on it.\n• Put a +1/+1 counter on each Bird you control.\n• Draw a card."),
    )
}
