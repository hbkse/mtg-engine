use crate::helpers::*;
use crate::ids::MARSHALS_PATHCRUISER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Marshals' Pathcruiser: When this Vehicle enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// Exhaust — {W}{U}{B}{R}{G}: This Vehicle becomes an artifact creature. Put two +1/+1 counters on it. (Activate each exhaust ability only once.)
// Crew 5
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MARSHALS_PATHCRUISER, "Marshals' Pathcruiser", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rule 701.23a: a search, then a shuffle.
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            )
            .with_text("When this Vehicle enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::exhaust(
                vec![Cost::Mana(cost("{W}{U}{B}{R}{G}"))],
                vec![],
                // Rule 611.2a: no duration stated, so it lasts while the
                // Vehicle stays on the battlefield.
                Effect::seq(vec![
                    becomes_artifact_creature(Objects::This, false),
                    put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
                ]),
                false,
            )
            .with_text("Exhaust — {W}{U}{B}{R}{G}: This Vehicle becomes an artifact creature. Put two +1/+1 counters on it."),
        )
        .with_ability(Ability::crew(5))
}
