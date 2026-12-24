use crate::helpers::*;
use crate::ids::CHIEF_MONTGOMERY_SCOTT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chief Montgomery Scott: Strange new worlds — {6}, {T}: You may put a creature or Spacecraft card from your hand onto the battlefield. It enters with X additional +1/+1 counters on it if it's a creature and X additional charge counters on it if it's a Spacecraft, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    let names = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    let spacecraft = |zone| ObjectFilter::in_zone(zone).subtype("Spacecraft");
    CardDefinition::creature(
        CHIEF_MONTGOMERY_SCOTT,
        "Chief Montgomery Scott",
        "{2}{G}{U}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().any_of(vec![
                        ObjectFilter::card_in_hand().with_type(CardType::Creature),
                        spacecraft(FilterZone::Hand),
                    ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("chosen"),
                // Rules 614.1c / 614.12: each kind of counter if it's that on the
                // battlefield, both for a Spacecraft creature.
                Effect::EntersWithCounters {
                    what: Objects::named("chosen"),
                    filter: ObjectFilter::creature(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: names(),
                },
                Effect::EntersWithCounters {
                    what: Objects::named("chosen"),
                    filter: spacecraft(FilterZone::Battlefield),
                    counter: charge(),
                    count: names(),
                },
                Effect::put_onto_battlefield(Objects::named("chosen")),
            ]),
        )
        .with_text("Strange new worlds — {6}, {T}: You may put a creature or Spacecraft card from your hand onto the battlefield. It enters with X additional +1/+1 counters on it if it's a creature and X additional charge counters on it if it's a Spacecraft, where X is the number of differently named lands you control."),
    )
}
