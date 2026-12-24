use crate::helpers::*;
use crate::ids::PLANAR_PORTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Planar Portal: {6}, {T}: Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PLANAR_PORTAL, "Planar Portal", "{6}").with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::Tap],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text(
            "{6}, {T}: Search your library for a card, put that card into your hand, then shuffle.",
        ),
    )
}
