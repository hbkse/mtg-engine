use crate::helpers::*;
use crate::ids::CARADORA_HEART_OF_ALACRIA;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Caradora, Heart of Alacria: When Caradora enters, you may search your library for a Mount or Vehicle card, reveal it, put it into your hand, then shuffle.
// If one or more +1/+1 counters would be put on a creature or Vehicle you control, that many plus one +1/+1 counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARADORA_HEART_OF_ALACRIA,
        "Caradora, Heart of Alacria",
        "{2}{G}{W}",
        &["Human", "Knight"],
        4,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .subtype("Mount")
                        .subtype("Vehicle"),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                }),
            },
        )
        .with_text("When Caradora enters, you may search your library for a Mount or Vehicle card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            creature_or_vehicle().you_control(),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::plus(1),
    }))
}
