use crate::helpers::*;
use crate::ids::BOGBREW_WITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bogbrew Witch: {2}, {T}: Search your library for a card named Festering Newt or Bubbling Cauldron, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let named = |name: &str| ObjectFilter::in_zone(FilterZone::Any).named(name);
    CardDefinition::creature(
        BOGBREW_WITCH,
        "Bogbrew Witch",
        "{3}{B}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            // Rule 701.23b: a search for a card with a stated quality may
            // find nothing.
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .any_of(vec![named("Festering Newt"), named("Bubbling Cauldron")]),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        )
        .with_text("{2}, {T}: Search your library for a card named Festering Newt or Bubbling Cauldron, put it onto the battlefield tapped, then shuffle."),
    )
}
