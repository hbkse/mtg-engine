use crate::ids::LOST_AURAMANCERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lost Auramancers: Vanishing 3 (This creature enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this creature dies, if it had no time counters on it, you may search your library for an enchantment card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOST_AURAMANCERS,
        "Lost Auramancers",
        "{2}{W}{W}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .vanishing(Some(3))
    .with_ability(
        // The counters are judged as it last existed (rule 603.10a).
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_counter(CounterKind::time()),
            })),
            vec![],
            Effect::Optional { effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Enchantment),
                1,
                CardDestination::Battlefield,
            )) },
        )
        .with_text("When this creature dies, if it had no time counters on it, you may search your library for an enchantment card, put it onto the battlefield, then shuffle."),
    )
}
