use crate::ids::VISION_QUEST;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Vision Quest: Search your library and/or graveyard for an artifact creature card with mana value X or less and put it onto the battlefield with X additional +1/+1 counters on it. If X is 4 or greater, it gains haste until end of turn. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISION_QUEST, "Vision Quest", "{X}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 608.2d, 701.23a: the library, the graveyard or both;
            // only a library searched is shuffled.
            Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(Creature)
                        .with(Predicate::Type(vec![Artifact]))
                        .max_mana_value_amount(Amount::X),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }
            })
            .named("found"),
            // Rule 614.1c: it enters with the counters.
            Effect::PutOntoBattlefield {
                what: Objects::named("found"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::X)],
            }
            .named("entered"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 4,
                },
                Effect::gain_keyword(Objects::named("entered"), Haste),
            ),
        ]),
    )
}
