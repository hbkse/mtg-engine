use crate::ids::RAMPANT_REJUVENATOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rampant Rejuvenator: This creature enters with two +1/+1 counters on it.
// When this creature dies, search your library for up to X basic land cards, where X is this creature's power, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMPANT_REJUVENATOR,
        "Rampant Rejuvenator", "{3}{G}", &["Plant", "Hydra"], 0, 0)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        // Its power as it last existed on the battlefield (rule 608.2h).
        Ability::when_dies(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::basic_land_card_in_library(),
            max: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
            together: vec![],
            destination: CardDestination::Battlefield,
        })
        .with_text("When this creature dies, search your library for up to X basic land cards, where X is this creature's power, put them onto the battlefield, then shuffle."),
    )
}
