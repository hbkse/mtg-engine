use crate::helpers::*;
use crate::ids::ALPINE_HOUNDMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Alpine Houndmaster: When this creature enters, you may search your library for a card named Alpine Watchdog and/or a card named Igneous Cur, reveal them, put them into your hand, then shuffle.
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of other attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALPINE_HOUNDMASTER,
        "Alpine Houndmaster",
        "{R}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            // Rule 701.23h: one search for both cards, each up to one.
            effect: Box::new(Effect::search_library_for_each(
                vec![
                    ObjectFilter::card_in_library().named("Alpine Watchdog"),
                    ObjectFilter::card_in_library().named("Igneous Cur"),
                ],
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for a card named Alpine Watchdog and/or a card named Igneous Cur, reveal them, put them into your hand, then shuffle."),
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(ObjectFilter::creature().attacking().other()),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of other attacking creatures."),
    )
}
