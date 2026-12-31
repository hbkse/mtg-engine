use crate::helpers::*;
use crate::ids::THE_WAR_DOCTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The War Doctor: Whenever one or more other permanents phase out and whenever one or more other cards are put into exile from anywhere, put a time counter on The War Doctor.
// Whenever The War Doctor attacks, it deals damage equal to the number of time counters on it to any target. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_WAR_DOCTOR, "The War Doctor", "{2}{R}{W}", &["Time Lord", "Doctor"], 3, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::OneOrMore(
                        EventFilter::new(EventKind::PhasedOut)
                            .object(ObjectFilter::in_zone(FilterZone::Any).other()),
                    ),
                    // A token isn't a card (rule 111.1).
                    Trigger::OneOrMore(
                        EventFilter::new(EventKind::ZoneChange)
                            .to(FilterZone::Exile)
                            .object(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .represented_by_card()
                                    .other(),
                            ),
                    ),
                ]),
                vec![],
                put_counters(Objects::This, CounterKind::time(), 1),
            )
            .with_text("Whenever one or more other permanents phase out and whenever one or more other cards are put into exile from anywhere, put a time counter on The War Doctor."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::DealDamage {
 from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::time()),
                        },
                    }.named("damaged"),
Effect::exile_instead_of_dying(Objects::Matching(ObjectFilter::creature().among(Objects::named("damaged")))),
                ]),
            )
            .with_text("Whenever The War Doctor attacks, it deals damage equal to the number of time counters on it to any target. If a creature dealt damage this way would die this turn, exile it instead."),
        )
}
