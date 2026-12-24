use crate::ids::BALDUVIAN_FALLEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Balduvian Fallen: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Whenever this creature's cumulative upkeep is paid, it gets +1/+0 until end of turn for each {B} or {R} spent this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_FALLEN,
        "Balduvian Fallen",
        "{3}{B}",
        &["Zombie"],
        3,
        5,
    )
    .with_ability(Ability::cumulative_upkeep("{1}"))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CumulativeUpkeepPaid)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            // Rules 603.2 / 702.24a: the mana that payment spent.
            Effect::Pump {
                what: Objects::This,
                power: Amount::EventManaSpent(ManaSpent::OfTypes(vec![
                    ManaType::Black,
                    ManaType::Red,
                ])),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature's cumulative upkeep is paid, it gets +1/+0 until end of turn for each {B} or {R} spent this way."),
    )
}
